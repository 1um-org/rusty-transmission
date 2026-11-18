# Audit schedule 2: real state and next cells (COORD 28, track A, 2026-11-18)

Replaces the cell plan of `handover/schedule.md` §2 (its §3 gotchas and §1 file lists stay valid). State is as of `port` d2c469a1 (D-649). Sources: `git log port`, DECISIONS D-614..D-649 and the COORD blocks up to D-3301, `handover/coord-1..27.md`, `handover/audit-batch-*.md`, `docs/audit/batches/*/*.md`, `target/sched/inflight-{A,B,C}.txt`. Worker extractions with per-source rows: `target/sched/s2-ho-{1,2,3}.tsv`, `s2-dec-{1,2}.tsv`, `s2-units.tsv` (unit, files, depends). Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, V `variant*.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`, SC scripts. W = wide (API change rippling to more than about 10 files). A COORD re-reads the unit's `Where` line and runs `cargo check` before publishing its in-flight list: these lists are grep/plan-derived.

## 1. Status of every unit (182 = 176 planned + BUG-62..65, RW-02b, HK-14)

### 1a. Done (79)
| Group | Units | Integrated by |
|---|---|---|
| HK (15) | HK-01..06, HK-09, HK-11, UNS-00 · HK-07, HK-08, HK-10, HK-12 · HK-13 · HK-14 | B01 62a4b62 (docker-ci PASS) · B02 (D-629, docker-ci PASS) · TB15 48bc4037 (D-637) · C16 66c89695 (D-638) |
| B02 bugs (7) | BUG-53, 56, 57, 58, 59, 60, 61 | B02 (D-629); BUG-59/61 follow-up verification in A11 (D-639) |
| B03 (8) + BUG-62 | BUG-04, 05, 20, 23, 26, 27, 28, 35 · BUG-62 | B03 (D-631, docker-ci PASS) · TB13 ed32277a (D-635) |
| Track A cells | BUG-01, 02, 03, 16c, 17 (B9), 29, 42, 43c, 43d, 47 · BUG-43a, 17 (B8) · BUG-15b · 43d close fix | A11 (D-639) · A19 (D-641; owed Miri runs done there) · A22 64b9d6f8 (D-648) · A27 12a98ee8 (D-3301) |
| Track B cells | BUG-16a, 19, 21, 30 · BUG-14, 63 · BUG-10*, 11a, 11b, 36, 64, 42 (S hunk) · BUG-41 | TB13 (D-635) · TB15 (D-637) · TB17 (D-644) · TB23 72e3c43e (D-646) |
| Track C cells | BUG-46, 50a · BUG-37, 39, 45, 50c, 52 · BUG-06, 51b · BUG-65 · BUG-08, 09 | B04a (D-627) · C10 (D-630) · C12/C14 (D-633, D-636) · C16 0542604f (D-638) · C18 (D-640) |
| UNS (9) | UNS-21, 24 · 22, 23, 25 · 17b, 26 · 13a, 13b | C14 (D-636) · C16 (D-638) · C18 (D-640) · C24 (D-647) |
| RW (4) | RW-02 + RW-02b · RW-30 · RW-28 | C14 2457f02e + C18 cbc614d6 (D-640) · TB15 7127b192 · C20 c390fcee (D-645) |

*BUG-10 is closed by D-644 but its doc lists a residual (see 1b); counted as partial below, so the BUG done count is 51.

### 1b. Partial (4), in flight (6), open (93)
| Unit | Status | What is still open and where it is written down |
|---|---|---|
| BUG-10 | partial | `on_verify_started/on_verify_done` still set `verify_state_` on the worker thread (TORRENT-XTHREAD half; `docs/audit/batches/TB17/BUG-10.md:9`, D-2301). Proposed: fold into BUG-12 (same file T). |
| BUG-38 | partial, rest in flight C | DISKIO-B11/12/14 + B13 non-wide on port (D-644, D-647). Rest = tr_buffer raw callers in announcer_udp, peer_io, peer_socket, webseed (C26 PEER), peer_msgs.rs:2288,2300,3492,3895,3917,4140 (NOT in C26: after BUG-31), verify.rs:437, inout tr_ioRead/Write raw (C24/BUG-38*.md) |
| BUG-43b | partial, part in flight C | B2/B3 on port (D-3004); utils_ev guard hunk in C26 PEER; still OPEN and unassigned: announcer_udp.rs mediator `sendto` and `tau_tracker::sendto` raw signature (`A19/BUG-43b.md:22`, D-2505). Proposed: with BUG-24 (same file). |
| BUG-50b | partial | B6, B7, B8, B9 overflow, B11, B12, B13, UB-remote-100 on port (C10 8bd452c2). Open: SHIM-B10 injective `bformat!` and SHIM-B9 argument kind (D-1619): wide, 35 files (`handover/wide-files.md`). Fallible writers not wired into all call sites (D-1612). |
| BUG-31 | in flight B (TB25, branch B25) | wide; file list `target/sched/inflight-B.txt` |
| BUG-15a, 40, 54, 07 | in flight C (C26, gating now) | `target/sched/inflight-C.txt` (SES, PEER parts) |
| UNS-13c | in flight C (C26 CACHE) | cache.rs, watchdir*, disk tests |
| BUG (15 open) | open | BUG-34, 44, 24, 25, 11c, 12, 13, 16b, 32, 33, 49, 51a, 55a, 55b, 55c |
| UNS (20 open) | open | UNS-01..12 (incl. 09a/b), 14, 15, 16, 17a, 18, 19, 20 |
| RW (36), RS (17), DC (5) | open | all except RW-02, 02b, 28, 30 |

## 2. Open and partial units: unmet dependencies, files, width, size
Deps already integrated are not listed. "C26" = waits for track C's current cell; "31" = waits for BUG-31.

| Unit | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|
| BUG-34 | 31 | quark.rs, interned_string.rs, variant_benc.rs, variant_json.rs (V) | | M |
| BUG-32 | 31 | benc.rs, variant_json.rs, variant.rs, variant_benc.rs, handlers in torrent_metainfo.rs, announcer_http.rs (V) | | M |
| BUG-33 | none (files held by 31) | serializer.rs | | S |
| BUG-51a | 34 | utils/src/edit.rs, show.rs, create.rs | | S |
| BUG-44 | none (files held by 31, C26) | 18 files: utils.rs, error.rs, daemon.rs, daemon_posix.rs, blocklist, inout, net, natpmp, subprocess_posix, tr_lpd, tr_udp, watchdir_inotify, remote.rs, difftest-lib.rs, tests (PM, R) | W | M |
| BUG-49 | 44 | log.rs, utils.rs, error.rs, crypto_utils*.rs, clients.rs, bitfield.rs, daemon.rs, tests bitfield/utils/platform | | M |
| BUG-50b rest | none (35 files held) | shim/strings.rs, shim/fmt.rs, shim/mod.rs + 32 call-site files (S, T, R, RS, FX) | W | L |
| BUG-12 (+10 rest) | 15a (C26) | T, torrent_ctor.rs, completion.rs | | M |
| BUG-16b | 15a (C26) | S, tr_udp.rs | | M |
| BUG-55a | 15a (C26) | S + callers in R, daemon, utils, tests (unsafe fn markers, PD-8) | near-W | M |
| BUG-24 (+43b sendto) | C26 (announcer_udp, tests/announcer_udp_test), 31 (PM) | announcer.rs, announcer_udp.rs, announcer_http.rs, announce_list.rs, tests/announcer_udp_test.rs, call sites in T, PM | | M |
| BUG-25 | 24 | announcer_udp.rs | | S |
| BUG-55b | 31 (PM) | PM | | S |
| BUG-11c | C26 (T, S), 31 (R, PM) | T + subscribers in PM, S; R:2240-2312 | | L |
| BUG-13 | 11c, 12 | T, torrent_ctor.rs, torrents.rs + callers R, daemon, utils, tests | near-W | L |
| BUG-55c | 24, 13 | file_piece_map.rs, torrent_files.rs, torrent_magnet.rs, resume.rs, announcer list | | S |
| UNS-01 | – | shim/global.rs, R, PM | | S |
| UNS-02 | 15a | shim/conc.rs, S, T:468, PM (13 sites) | | S |
| UNS-03 | – | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-04 | – | shim/ptr.rs + `.get()` sites in PM, peer_io, ip_cache, announcer_udp, mediators | near-W | L |
| UNS-05 | 12 | T, session_thread.rs, torrent_magnet.rs, makemeta, verify + every `AssertSend::new` site (BUG-15b's 20 files, incl. 43d test) | near-W | M |
| UNS-06 | 40 | web.rs, announcer_http.rs, R, webseed.rs, ip_cache.rs | | M |
| UNS-07 | 13, UNS-05 | T, resume.rs, R | | L |
| UNS-08 | UNS-02 | PM, PMsg, resume.rs, tests/tr_peer_info_test.rs | | M |
| UNS-09a / 09b | UNS-04 / 09a, 31 | peer_socket.rs, peer_io.rs / PMsg, tests handshake, peer_msgs | | M/M |
| UNS-10 | 24, 25, UNS-06 | announcer.rs, announcer_udp.rs, announce_list.rs, tests | | M |
| UNS-11 | 55c, UNS-07 | resume.rs, torrent_files.rs, magnet_metainfo.rs, torrent_magnet.rs, tests | | M |
| UNS-12 | 31, 32, 34 | V, serializer.rs, quark.rs, interned_string.rs, tests | | M |
| UNS-14 | UNS-04 | net.rs, web_utils.rs, ip_cache.rs, blocklist.rs, tests | | M |
| UNS-15 | 44, 49 | utils.rs, platform.rs, crypto_utils.rs, clients.rs, bitfield.rs, log.rs, error.rs | | M |
| UNS-16 | 50b | shim/{time,sys,gtest,strings}.rs, FX, log.rs, create.rs, show.rs, daemon.rs, tr_getopt.rs (+ BUG-50c SHIM-B16 unsafe, D-1622) | | M |
| UNS-17a | 43b rest, 31 | tr_dht.rs, tr_udp.rs, tr_lpd.rs, tr_utp.rs, timer_ev.rs, tests | | M |
| UNS-18 | 13, UNS-01, UNS-06 | R, api_compat.rs, tests/rpc_test.rs | | M |
| UNS-19 | 51a, UNS-12 | daemon.rs, utils/src/{create,edit,show,remote}.rs | | M |
| UNS-20 | – (files held by 31: main.rs; C26: session_modes.rs) | tools/difftest bins: difftest-peer.rs, difftest-lib.rs, difftest_peer/session_modes.rs, main.rs, lib_dht.rs | | M |
| RW-01 | – | tr_strbuf.rs + 51 files (S, T, R, RS, FX) | W | M (52 files) |
| RW-03→04→05→06, RW-07 | 32, UNS-12; 33, 19 | benc, variant_benc, variant_json, shim/rapidjson, variant.rs, serializer.rs, torrent_metainfo.rs (V) | | M,M,L,M,M |
| RW-16, RW-11 | UNS-11; – | resume.rs; cache.rs | | M, M |
| RW-08 | UNS-14 | net.rs, blocklist.rs + ripples, CG | W | L |
| RW-09, RW-10 | UNS-06, 40, 54; RW-09, UNS-04 | web.rs, utils.rs, S, CG; webseed.rs | | L, L |
| RW-12, 13a, 13b | UNS-09a; UNS-09b; 13a | handshake.rs; PMsg; PMsg | | M, M, L |
| RW-14, 15a, 15b, 15c | UNS-08; 14, 11c, UNS-04; 15a, 13b; 15b, RW-17 | peer_mgr_wishlist.rs, PM, T | | M, L, L, L |
| RW-27, 17, 18, 19 | 11c, UNS-07; 55a, UNS-18; 17, 16b; 18, RW-09 | T; S; S; S (+6 areas) | 19: W | L, L, M, L |
| RW-20, 21 | 24, UNS-10, 11c; 25, UNS-10 | announcer.rs; announcer_udp.rs | | L, M |
| RW-22, 23, 24, 25, 26 | RW-17, UNS-18; –; UNS-19, RW-09; UNS-19; 51a | R; RS; remote.rs (CG); daemon.rs, daemon_posix (CG); edit.rs | | L, M, L, M, S |
| RW-29 | 50c done, UNS-16 | FX | W | M |
| RW-31a..f | RW-08; 31a; 31b, UNS-09a; 31b, RW-23; 31b, RW-25; c, d, e | net; timer/utils_ev/tr_udp/tr_lpd/session_thread; watchdir_inotify, S, peer_io; RS; daemon; session_thread, shim/conc, tr-libevent-sys (all CG) | | S, L, L, L, M, L |
| RS-01 | category 3 done | every crate root + gen_mods.py | W | M |
| RS-02..16 | own RW units (RS-12 ← RW-31f; RS-16 ← UNS-20) | one area each | | M (07, 09: S) |
| RS-17 | RS-02..16 | all tests | W | M |
| DC-01→02→03→04→05 | all RS | removal log; crates; transmission.rs public API; sys crates (CG); final | 02, 03: W | M, M, M, S, M |

## 3. Owed items (nothing below is closed; closed ones dropped after checking: BUG-16a GM ran in HK-14 D-2202; BUG-03/42 Miri D-641; BUG-11a GM miri-TB17-tq-*; BUG-42 deferred hunks are on port; BUG-39 B18/move_test-201 D-1651; BUG-65 test patch C16; BUG-28 A07-B4 done)
| Kind | Item | Source |
|---|---|---|
| evidence | full ASan run (`scripts/asan.sh test`) never done, only narrowed groups | B01/HK-06.md |
| evidence | HK-08 10-min soak-long run; RW-30 default-path run; HK-13 `clean` tag/data removal not in logs; shellcheck not installed (bash -n only) | B02/HK-08.md, TB15/*, D-2104/2105 |
| evidence | BUG-56 `ut_udp.sh normal` (ref and rs) not run; BUG-57 and BUG-09 `u11.sh` measurement not run; BUG-59 u10d-wide check; BUG-58 differential/ci-inner not run by worker | B02/*.md, C18/BUG-09.md |
| evidence | BUG-61 ulimit 9-16 "cannot read" unexplained; docker `--read-only` mkdtemp abort not investigated | A11/FU.md |
| evidence | HK-10: 28 TB-only Miri rows without a TB verdict; baseline rc 1 (45 FAIL rows not in miri-allow.txt); `docs/audit/miri-tb-baseline.md` stale for BufferTest_Numbers | D-1402, coord-17 |
| Miri-only | BUG-38 compaction UB, BUG-43a timer, BUG-43b SB defect, BUG-39 DISKIO-B18: evidence is Miri or reasoning only; BUG-43a/b GM blocked by FFI | D-2304, D-2501, D-2502, D-1651 |
| no GR | BUG-02 i8 clamp (needs >127 peers), BUG-14 B19 (event_new not injectable), BUG-20 A05-B9, BUG-21 A05-B6/B8, BUG-27 LTEP metadata_size peer test, BUG-28 verify queue, BUG-41 getSiteName, BUG-43c B7 log, BUG-04 PW-B6 helper-level only, BUG-65 no failing-before | D-1703, D-2101, D-1206, coord-13, D-1204, D-1210, D-2901, coord-11, D-1212, D-2201 |
| deferred | BUG-10 rest, BUG-38 rest, BUG-43b announcer_udp sendto, BUG-50b rest (1b) · BUG-50c SHIM-B16 unsafe removal (→ UNS-16) · BUG-17 `c_str` removal (test-only → DC) · BUG-06 PW-B9 test socket pairs stay raw fds · rename_test ~709/737 loop checks left discarded (D-1652, needs a unit) · session.rs `alt_speed_mediator_` unused · ip_cache `update_addr` safe wrapper has no caller (→ DC) · BUG-30 `sanitize_subpath` open question · BUG-53 libpsl link-test path | 1b, D-1622, A19/BUG-17.md, D-1801, coord-19, coord-17, coord-13, B02 |
| exceptions | PD-8 growth BUG-15b +27 (UNS-05 removes; one more in the 43d test, D-3301); test-only unsafe growth accepted: D-1213, D-1711, D-1712, D-1906, D-2101, D-2509, D-3006; GL/GPe BUG-45 client diffs (D-1602; difftest classifiers should label them, coord-10); BUG-43c GL dht 31 diffs (D-2400); UNS-23 gzip CRC fallback DEV rpcimpl.506; UNS-26 DEV natpmp.010/011; UNS-13a rustix not adopted (D-3000); RUSTSEC-2024-0436 ignored until 2027-02-17; BUG-60 comparers not merged (D-1414); compile-failure "before" runs (D-1601, D-1801) | as listed |
| gates | no docker-ci since 973e1132 (D-3301): TB23, C24, A22 had none; next checkpoint due after 3 more cells (D-649). TB17 pre-C18 head gates not re-run (D-2309). Batch GDCs owed for B04..B11 (§4c). | D-649 |
| tell user | permission-denied, not worked around: `docs/audit/files/tools/rpcdiff/report.py.md` not written (D-622); removal of stale `target/gpe.lock`, `target/heavyB.lock` (D-628, D-631); rsync into worktree `upstream/` (coord-22); `target/wt/A11-BUG-29-before` not fully deletable (root-owned, coord-11); OWNER removed BUG-51b DEV rows on user approval (D-634). `target/soak-long` is the user's soak: never touch. | |
| leftovers | 60 worktrees under `target/wt/` (closed cells: A11, A19*, A21, A22, A27, B03, B23-BUG-41, C12*, C14*, C16*, C18*, C20, C24*, TB13*, TB15*, TB17*); build dirs still present in closed cells C18Rb, TB13-BUG-19, TB13-BUG-62, TB15, TB15-BUG-14, TB15-BUG-63 (D-640: owner COORDs delete). Copy roots `target/g2root`, `target/b25-gate-copy` (B25 in use), `target/wt/B23-gate-1-copy`. 58 unit branches not ancestors of `port` (content landed by cherry-pick/rebase; not re-verified hunk by hunk). Stashes: TB13-gate-mods, TB13-gate-mods-2, B03 WIP, C10 p4 log edits (all ci-log copies). Locks now: `target/heavyB.lock` (stale), `target/heavyB1.lock` (B25 live). Disk: 41 GiB free. | git worktree/branch/stash list, `ls target` |

## 4. Next cells (tracks A, B, C)
Rule: a cell starts when its deps are on `port` and its files are disjoint from every in-flight cell; "after X hands F" = X commits its hunk in F first (D-643 pattern). Wide units: one opus worker, files published in `target/sched/inflight-<track>.txt` first. Fillers from a later category (UNS/RW during BUG) are marked F: allowed by D-619 only when deps are met and files are free (the OWNER rules on each, as for UNS-13a/b, RW-28, UNS-20).

### 4a. BUG category (rest)
| Step | Track A | Track B | Track C | Starts when |
|---|---|---|---|---|
| 1 (now) | A28-EV: owed evidence, no source edits: GA full, `ut_udp.sh normal`, `u11.sh` (BUG-09/57), soak-long 10 min (HK-08), u10d-wide (BUG-59), BUG-61 probes; checkpoint docker-ci once C26 lands (D-649) | BUG-31 W (running) | C26 (gating) | now |
| 2 | UNS-20 F (difftest bins; main.rs:255 last, after 31) | BUG-31 | BUG-16b → BUG-12 + BUG-10 rest (S, tr_udp, T, torrent_ctor, completion) | C26 on port |
| 3 | BUG-44 W (18 files; tr_udp.rs after C hands it; difftest-lib.rs after UNS-20) | BUG-38 rest (PMsg tr_buffer hunks) → BUG-34 → BUG-32 → BUG-33 → BUG-51a (PMsg, V, quark, interned_string, benc, serializer, torrent_metainfo + announcer_http handler hunks, utils edit/show/create) | step-2 cell continues; then RW-11 F (cache.rs) | BUG-31 on port |
| 4 | BUG-49 (log, utils, error, crypto*, clients, bitfield, daemon.rs) | BUG-24 → BUG-25 → BUG-43b sendto → BUG-55b (announcer*, announce_list, announcer_udp_test, PM; T call sites) | BUG-55a (S + callers; daemon.rs after BUG-49 hands it) | BUG-44 on port; B's step-3 cell on port |
| 5 | BUG-11c → BUG-13 (T, torrents, torrent_ctor, R, PM/S subscribers, daemon/utils callers) | UNS-12 F (V, serializer, quark) | UNS-17a F (tr_dht/udp/lpd/utp, timer_ev; S mediator hunks after A hands S) | step 4 on port |
| 6 | BUG-50b rest W (35 files) | BUG-55c (file_piece_map, torrent_files, resume first; torrent_magnet, announcer* after 50b hands them) | RW-26 F (edit.rs); batch GDCs (one at a time, `target/gdc.lock`) | step 5 on port |

Beside each BUG wide unit: BUG-31 ‖ C26, A28-EV, UNS-20 (C26 files). BUG-44 ‖ B's variant cell (disjoint) and C's BUG-12. BUG-50b rest ‖ BUG-55c (with hand-over), RW-26, GDC runs; nothing else is outside its 35 files.

### 4b. UNS, RW, RS, DC (coarser: hot files force most serialization; re-check per cell)
| Step | Track A | Track B | Track C |
|---|---|---|---|
| 7 | UNS-03 W | UNS-12 (if not done in 5), then UNS-15 (utils.rs after UNS-03 hands it) | UNS-16 → UNS-19 (show.rs, remote.rs after UNS-03) |
| 8 | UNS-01 → UNS-02 → UNS-08 (PM chain; T:468 hunk first) | UNS-05 (AssertSend sites; T after UNS-02's hunk) | UNS-06 → UNS-10 (web, announcer*; R and ip_cache hunks after A's chain) |
| 9 | UNS-04 → UNS-14 → UNS-09a → UNS-09b (ptr, net/ip_cache/blocklist, peer_io, PMsg) | UNS-07 → UNS-11 (T, resume, R, torrent_files) | UNS-18 (R, api_compat; after UNS-07's R hunk) |
| 10 | RW-01 W (52 files) | RW-12 → RW-13a → RW-13b (handshake, PMsg) | RW-03 → RW-04 → RW-05 (benc, json, variant; handler hunks in torrent_metainfo/announcer_http after RW-01) |
| 11 | RW-08 W (net, blocklist, CG) | RW-14 → RW-15a → RW-15b (wishlist, PM, T) | RW-06 → RW-07 → RW-16 (serializer, torrent_metainfo, resume) |
| 12 | RW-29 W (FX) | RW-09 → RW-10 (web, utils, S, CG; webseed) | RW-20 → RW-21 (announcer core, UDP tracker) |
| 13 | RW-27 → RW-17 → RW-18 → RW-15c (T, S, PM) | RW-23 → RW-26 (RS, edit; if not filled) | RW-24 → RW-25 (remote, daemon; CG one at a time) |
| 14 | RW-19 W (S ownership, 6 areas) | RW-22 (R) after RW-19's R hunks | RW-31a (net) |
| 15 | RW-31b → OWNER go/no-go (PD-7) | – | – |
| 16 | RW-31c | RW-31d | RW-31e; then RW-31f alone (CG) |
| 17 | RS-01 W | – | – |
| 18 | RS-02, RS-03, RS-12 | RS-04, RS-05, RS-07 | RS-06, RS-08, RS-09 |
| 19 | RS-10, RS-11 | RS-13, RS-14 | RS-15, RS-16 |
| 20 | RS-17 W | – | – |
| 21 | DC-01 → DC-02 W → DC-03 W → DC-04 → DC-05 | – | – |

Beside the later wide units: UNS-03 ‖ UNS-12, UNS-16 (minus show/remote). RW-01 ‖ RW-12/13 (handshake, PMsg) and RW-03..05 (variant files). RW-08 ‖ RW-14/15 and RW-06/07/16. RW-29 ‖ RW-09/10, RW-20/21. RW-19 ‖ RW-31a, RW-24/25 if not done. RS-01, RS-17, DC-02, DC-03 run alone (they touch every crate); only scripts-only owed evidence may run beside them.

### 4c. Batch completion (its docker-ci is due right after; one GDC machine-wide, `NO_CACHE=1` where marked)
| Batch | Complete after | | Batch | Complete after |
|---|---|---|---|---|
| B04 | step 3 B (BUG-34) | | B12 | step 9 (UNS-01..06, 21..23) |
| B05 | step 3 A (BUG-44) + C26 | | B13 | step 9 (UNS-04, 07, 08; 24, 25 done) |
| B07 | step 3 C (BUG-16b) + C26 | | B14 | step 9 (UNS-09a/b, 10, 11, 12; 13a-c done) |
| B09 | step 3 B (38 PMsg rest, 32, 33) + C26 | | B15 | step 9 (UNS-14..20, 17a; 17b, 26 done), NO_CACHE (last UNS) |
| B08 | step 4 B (24, 25, 43b) | | B16 / B17 / B18 | step 11 / step 12 / step 13 |
| B06 | step 5 A (11c; 12 in step 2-3) | | B19 / B20 / B21 | step 14 / step 14 / step 16 (NO_CACHE) |
| B10 | step 6 A (50b), 49, 51a | | B22 / B23 | step 18 / step 20 (NO_CACHE) |
| B11 | step 6 B (55c), NO_CACHE (last BUG batch) | | B24 | step 21 (DC-05 NO_CACHE) |

B01, B02, B03 are complete with docker-ci PASS.

## 5. Totals
| Category | Units | Done | Partial | In flight | Open |
|---|---|---|---|---|---|
| HK (incl. UNS-00, HK-14) | 15 | 15 | 0 | 0 | 0 |
| BUG | 75 | 51 | 4 (10, 38, 43b, 50b) | 5 (31, 15a, 40, 54, 07) | 15 |
| UNS | 30 | 9 | 0 | 1 (13c) | 20 |
| RW | 40 | 4 | 0 | 0 | 36 |
| RS / DC | 17 / 5 | 0 | 0 | 0 | 17 / 5 |
| All | 182 | 79 | 4 | 6 | 93 |

Latest gate on `port` (A27, 973e1132, `ci-logs/ci-A27.log`, D-3301): CI PASSED 1064 passed / 0 failed / 12 ignored, count-unsafe TOTAL 3618 (MISSING 0); DOCKER-CI PASS arm64 + amd64. Unsafe target path (PLAN §6): 3926 at start, category-1 checkpoint ≤ 3926 + PD-8, then ≤ 2,500 after UNS.
