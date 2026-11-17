# Audit schedule: B02..B24 on up to 3 parallel COORD tracks (COORD 2, 2026-11-17)

Planning only. Sources: `docs/audit/PLAN.md` §2/§3/§7 and the five `PLAN-units-*.md` files (unit → files, Depends, Parallel). Paths below drop `crates/libtransmission/src/`. Extraction scratch: `target/sched/*.tsv` (haiku output, spot-checked; UNS-04 corrected by hand). A unit's own file list stays authoritative: a COORD re-reads it before starting.

Conventions: `*` = `Parallel: n`. **W** = wide unit (touches most areas): runs with no other Rust-source unit in flight (scripts/docs-only work may continue). W units: BUG-15b, BUG-31, BUG-44, BUG-41, UNS-03, RW-29, RW-08, RW-19, RS-01, RS-17, DC-02, DC-03. Hot: `session.rs` S, `torrent.rs` T, `peer_mgr.rs` PM, `variant*.rs` V, `rpcimpl.rs` R, `peer_msgs.rs` PMsg, scripts SC, `Cargo.toml/Cargo.lock/vendor` CG, `tests/test_fixtures.rs` FX.

## 1. Batches: files, hot files, cross-batch dependencies

| B | Units (`*` = Parallel n) | Main files | Hot | Depends on other batches |
|---|---|---|---|---|
| B02 | HK-07, HK-08, HK-10, HK-12, BUG-53, BUG-56, BUG-57, BUG-58, BUG-59, BUG-60, BUG-61 | docker/daemon/*, docker-ci.sh, docker-build.sh, u11.sh, soak*.sh, dev.sh, tools/soak/driver.py, miri.sh, docs/audit/miri-tb-baseline.md, review/tools-uncovered.md; BUG-53: asan-leaks.py, miri-native/shims.c, tr-{libpsl,miniupnpc,libevent}-sys/build.rs, tr-{libb64,libdeflate}-sys/tests/link.rs, tools/difftest/src/bin/*; BUG-56: tools/swarm/{dhtlab,tracker,ut_udp,webseed}.py, ut_udp.sh; BUG-57: tools/soak/{analyse,sampler}.py, tools/u10c/measure.py, tools/u11/stall.py; BUG-58: tools/rpcdiff/{capture_remote,rpcdiff,report}.py, tools/diskcompat/{compare,scenario}.py; BUG-59: tools/devcheck/devcheck.py, tools/depgraph/depgraph.py, tools/pass-compare/pass_compare.py, tools/u10d/check.py; BUG-60: tools/difftest/{compare,compare_lib,compare_peer}.py; BUG-61: tools/difftest/cpp/{build.sh,driver.cc,driver_lib.cc,driver_peer.cc,driver_peer_session.inc} | SC | HK-07, BUG-53 ← HK-06; HK-10 ← HK-06, HK-02 (B01). HK-12: none. BUG-61 ← BUG-53 (lands with it); BUG-57 ← HK-08 (before BUG-09 in B11); BUG-56, 58, 59, 60: none (any order, no file overlap) |
| B03 | BUG-04, 05, 26, 27, 28, 35, 20, 23 | peer_msgs, block_info, bitfield, completion, torrent_metainfo, torrent_files, torrent_magnet, magnet_metainfo, resume, cache, rpc_server, announcer, announcer_http | S (35), R (20), PMsg | B01 only |
| B04 | BUG-46, 16a, 15b*W, 31*W, 34, 50a, 08 | observable; timer_ev, rpc_server; shim/{ptr,global,slice}, serializer, announcer_udp + call sites; variant*, makemeta, tr_dht; quark, interned_string; tr_strbuf, shim/{locale,strings,gtest}, tr_getopt, crates/utils/src/*, daemon.rs; peer_mse, peer_io, handshake, peer_common, tr_arc4 | S, T, PM, V, PMsg | B01 only (internal: 34 ← 31) |
| B05 | BUG-10, 15a*, 29, 40, 44*W, 47, 07, 06 | torrent, completion, verify; session_thread, daemon.rs, web; makemeta, utils/create.rs; utils.rs, error.rs, utils/remote.rs + call sites; subprocess_posix; bandwidth, peer_io, webseed; handshake | S, T, R | 10 ← 16a; 15a ← 15b (B04) |
| B06 | BUG-01, 02, 03, 11a, 11b*, 11c*, 12* | peer_mgr, peer_mgr_wishlist, torrent, torrent_queue, completion, file_piece_map, torrent_ctor | S, T, PM, R | 01, 11c ← 46 (B04); 12 ← 15a (B05), 05 (B03) |
| B07 | BUG-14*, 16b*, 16c, 17, 19*, 21, 54 | session, stats, tr_udp, session_alt_speeds, session_id, rpc_server, api_compat, serializer, web, announcer_udp, ip_cache | S, R | 16b ← 15a, 54 ← 40 (B05); 21 ← 16a (B04); 54 ← HK-08 (B02) |
| B08 | BUG-24, 25*, 41*W, 42, 43a*, 43b*, 43c, 43d | announcer*, announce_list; net, blocklist, mime_types, peer_msgs, resume, tools/difftest; webseed, ip_cache; tr_dht, tr_lpd, tr_udp, tr_utp, utils_ev, port_forwarding*, timer_ev | S (43a), PM, PMsg | 24 ← 23, 41 ← 04 (B03); 43a ← 16a (B04) |
| B09 | BUG-30, 32*, 33*, 36, 37, 38*, 39, 45 | torrent_files, file_piece_map; benc, V, torrent_metainfo, announcer_http; serializer; file_posix, inout, open_files, file, utils, makemeta, blocklist; file_capacity; watchdir*, tr_buffer; tests rename/file/move; crypto_utils*, clients | S (36), V | 32 ← 31, 33 ← 15b (B04) |
| B10 | BUG-49*, 50b, 50c, 51a, 51b, 52 | log, utils, error, crypto*, clients, bitfield, daemon.rs, difftest-lib.rs; shim/{conc,fmt,strings,time}, utils/remote.rs; shim/gtest, FX, p6_ue_regress; utils/{edit,show,create}.rs; daemon_posix | FX | 49 ← 05 (B03), 44, 47 (B05); 51a ← 34, 50a; 51b, 52 ← 50a (B04) |
| B11 | BUG-09*, 13*, 55a*, 55b*, 55c* | peer_msgs, peer_io; T, torrent_ctor, torrents, completion, R; S; PM; file_piece_map, torrent_files, torrent_magnet, resume | S, T, PM, R, PMsg | 09 ← 04 (B03), 08 (B04); 13 ← 11c, 12 (B06); 55a ← 15a (B05); 55b ← 41, 55c ← 24 (B08), 11b (B06) |
| B12 | UNS-01, 02*, 03*W, 05*, 06*, 21, 22, 23 | shim/global, R, PM; shim/conc, S, T; shim/{iter,fmt}, net, web_utils, webseed, announcer_http, utils, utils/{show,remote}; session_thread, torrent_magnet; web, ip_cache; crypto_utils; rpc_server, wildmat dep; rpc_server | S, T, PM, R, CG (21-23) | 01 ← BUG-02; 02 ← 15a; 03 ← 41; 05 ← 12, 15b; 06 ← 40; 23 ← 20 |
| B13 | UNS-04*, 07*, 08, 24, 25 | shim/ptr + `.get()` sites in PM, peer_io, ip_cache, announcer_udp, mediators; T, resume, R; PM, PMsg, resume; web_utils + psl list; crypto_utils_openssl | T, PM, R, PMsg, CG (24, 25) | 04 ← 15b, BUG-03; 07 ← 10, 13, UNS-05 (B12); 08 ← 41, UNS-02 (B12); 25 ← 45 (B09) |
| B14 | UNS-09a*, 09b*, 10, 11, 12*, 13a*, 13b, 13c* | peer_socket, peer_io; PMsg; announcer*, announce_list; resume, torrent_files, magnet; V, serializer, quark; file_posix, file, inout; lru_cache, open_files; cache, watchdir*, file tests | V, PMsg | 09a ← 08, UNS-04 (B13); 10 ← 24, 25, UNS-06 (B12); 11 ← 28, 55c, UNS-07 (B13); 12 ← 31, 32, 34; 13a ← 36, 38; 13c ← 35 |
| B15 | UNS-14, 15, 16, 17a*, 17b, 18*, 19, 20, 26 | net, web_utils, ip_cache, blocklist; utils, platform, crypto, clients, bitfield, log, error; shim/{time,sys,gtest,strings}, FX, utils bins, daemon.rs, getopt; tr_dht/udp/lpd/utp, timer_ev; utils_ev, port_forwarding*; R, api_compat; daemon + utils bins; tools/difftest/*; tr-libnatpmp-sys | R, FX, CG (26) | 14 ← UNS-04; 18 ← 13, 19, UNS-01, 06; 19 ← BUG-50a..52, UNS-12 (B14); 20 ← 53 (B02); 17a ← 43a/b; 17b, 26 ← 43d |
| B16 | RW-01, 02, 03*, 04*, 05*, 06*, 07, 16, 11 | tr_strbuf; values; benc, V, torrent_metainfo, announcer_http, shim/rapidjson, serializer; resume; cache | V | 03 ← 32, UNS-12; 06 ← 33, 19 (B07); 16 ← UNS-11; 11 ← UNS-13c (B14) |
| B17 | RW-08*W, 09*, 10, 28, 29*W, 30 | net, blocklist (+ripples); web, utils, S; webseed; port_forwarding_upnp; FX; soak*.sh | S, FX, SC, CG (08, 09) | 08 ← UNS-14; 28 ← UNS-17b; 29 ← UNS-16 (B15); 09 ← UNS-06, 54; 10 ← UNS-04, 42; 30 ← HK-07/08 |
| B18 | RW-12, 13a*, 13b*, 14*, 15a*, 15b* | handshake; PMsg; peer_mgr_wishlist, PM; PM, T | PM, T, PMsg | 12 ← UNS-09a; 13a ← UNS-09b; 13b ← BUG-09; 14 ← UNS-08; 15a ← 11c, UNS-04 |
| B19 | RW-27*, 17*, 18*, 19*W, 15c*, 20*, 21 | T; S (+C-API callers); PM; announcer; announcer_udp | S, T, PM | 27 ← UNS-07; 17 ← 55a, UNS-18 (B15); 19 ← 43a, RW-09 (B17); 15c ← 15b (B18); 20/21 ← UNS-10 |
| B20 | RW-22*, 23, 24, 25, 26 | R; rpc_server; utils/remote.rs; daemon.rs, daemon_posix; utils/edit.rs | R, CG (24, 25) | 22 ← RW-17, 19 (B19); 24 ← RW-09 (B17), UNS-19; 25 ← UNS-19; 23 ← BUG-20/21 only |
| B21 | RW-31a, 31b*, 31c*, 31d, 31e, 31f* | net; timer_ev, timer, utils_ev, tr_udp, tr_lpd, session_thread; watchdir_inotify, S, peer_io; rpc_server; daemon; shim/conc, tr-libevent-sys | S, CG | 31a ← RW-08 (B17); 31d ← RW-23, 31e ← RW-25 (B20). PD-7 go/no-go after 31b |
| B22 | RS-01*W, RS-02..08 | every crate root + gen_mods.py; then one area each (peer-mgr, peer-wire, torrent, session, rpc, announcer, metainfo) | all | RS-01 ← category 3 done; RS-02..08 ← their RW units |
| B23 | RS-09..16, RS-17W | one area each (variant, disk-io, net-web, dht-udp, core-utils, shim, utils/daemon, scripts/tools); RS-17 all tests | SC (16), FX (17) | RS-12 ← RW-31f; RS-17 ← RS-02..15 |
| B24 | DC-01*, 02*W, 03*W, 04, HK-13, DC-05* | removal log, crates, transmission.rs, sys crates, CG; soak*.sh, docker/soak, tools/soak | SC, CG | all RS; HK-13 ← RW-30 (B17) |

## 2. Track schedule (A, B, C = three COORD tracks; one COORD per cell, at most 6 units per wave)

Reading of PD-1 used here: categories run in order (BUG after B01, UNS after all BUG, RW after all UNS, RS after all RW, DC last); inside a category, batches overlap where dependencies are met and files are disjoint. A step starts when the previous step's cells it depends on are integrated on `port`; a track may start its next cell early when the table allows it. Batch-end `docker-ci` (GDC) runs after the last cell of that batch.

| Step | Track A | Track B | Track C | Starts when |
|---|---|---|---|---|
| 0 | HK-12 (read-only audit; writes `docs/audit/review/tools-uncovered.md` only) | – | – | now, during B01 (touches nothing B01 touches) |
| 1 | B02a: HK-07 → HK-08, HK-10, BUG-53 + BUG-61, BUG-56 | B03 (8 units: two waves, 05 → 04, 28 first) | B04a: BUG-46, BUG-50a | B01 done (needs HK-02, HK-06, UNS-00 gates) |
| 1b | B02b: BUG-57 (after HK-08), BUG-58, BUG-59, BUG-60 (GDC B02) | – | – | B02a done (HK-08 integrated) |
| 2 | B04b: BUG-15b W, then BUG-31 W (alone) | (HK-07/08/10 may continue on A' if not finished; BUG-53 must be integrated first) | – | B03, B04a done |
| 3 | B04c: BUG-34, 16a, 08 (GDC B04) | B10a: BUG-50b, 50c, 52 | B09a: BUG-30, 33, 37, 39, 45 | step 2 done; B02 done |
| 4 | B05a: BUG-15a → 40, 10, 06, 29, 07 | BUG-32 → BUG-24 → BUG-25 | B08a + B07a: BUG-43c, 43d, 16c, 17 | B04 done |
| 5 | B05b: BUG-44 W → BUG-47 (GDC B05) | – | – | step 4 done |
| 6 | B06a: BUG-01 → 03, 02, 11a → 11b → 11c | B10b: BUG-49, 51a, 51b (GDC B10) | B11a: BUG-09 | B05 done |
| 7 | B06b: BUG-12 (GDC B06) | B09b: BUG-36 | BUG-42 (B08) | B06a done |
| 8 | B07b: BUG-14, 16b, 19, 21, 54 (GDC B07) | B09b: BUG-38 (GDC B09) | – | step 7 done (36 out of S; 42 out of ip_cache) |
| 9 | BUG-41 W (B08) | – | – | B07 done |
| 10 | B08b: BUG-43a → 43b (GDC B08) | B11b: BUG-13, BUG-55b | – | BUG-41 done |
| 11 | B11c: BUG-55a → 55c (GDC B11, NO_CACHE: last BUG batch) | – | – | 43a, 13 done |
| 12 | B12a: UNS-01, 02, 05, 06 | B14a: UNS-13a → 13b → 13c | B14b: UNS-12 → UNS-21 → UNS-25 (B13) | category 1 done |
| 13 | B12b: UNS-03 W → UNS-22, 23 (GDC B12) | – | – | step 12 done |
| 14 | B13: UNS-04 → 07, 08, 24 (GDC B13) | B15a: UNS-15 → UNS-16 | B15b: UNS-20, then UNS-17b → 26 once UNS-04's site list is known not to touch port_forwarding* | B12 done |
| 15 | B14c: UNS-09a → 09b, 10, 11 (GDC B14) | B15c: UNS-14, UNS-17a | B15d: UNS-18, UNS-19 (GDC B15 after B15a-d, NO_CACHE) | B13 done |
| 16 | B16a: RW-03 → 04 → 05 → 06 → 07 | B16b: RW-01, 02, 16, 11 (GDC B16 after both) | B17a: RW-30, RW-28, RW-09 → RW-10 | category 2 done |
| 17 | RW-29 W, then RW-08 W (GDC B17) | – | – | step 16 done |
| 18 | B18: RW-12, 13a → 13b, 14 → 15a → 15b (GDC B18) | B19a: RW-20, RW-21 | B20a: RW-23, 26, 24, 25 | B17 done |
| 19 | B19b: RW-27 → RW-17 → RW-18 → RW-15c | B21a: RW-31a | – | B18 done (15c ← 15b) |
| 20 | RW-19 W alone (GDC B19) | – | – | step 19 done |
| 21 | B20b: RW-22 (GDC B20) | B21b: RW-31b → OWNER go/no-go (PD-7) | – | B19, B20a done |
| 22 | B21c: RW-31c | RW-31d | RW-31e | go; then RW-31f alone (GDC B21, NO_CACHE) |
| 23 | RS-01 W (B22) | – | – | category 3 done |
| 24 | RS-02, RS-03, RS-12 | RS-04, RS-05, RS-07 | RS-06, RS-08, RS-09 | RS-01 done; GDC B22 when RS-02..08 done |
| 25 | RS-10, RS-11 | RS-13, RS-14 | RS-15, RS-16 | step 24 done |
| 26 | RS-17 W (GDC B23, NO_CACHE) | – | – | RS-02..16 done |
| 27 | DC-01 → DC-02 W → DC-03 W → DC-04 | HK-13 (scripts/soak only) | – | category 4 done; DC-05 last (GDC NO_CACHE) |

Before B01 finishes: only step 0 (HK-12). Everything else waits for B01: every gate (G0 devcheck, count-unsafe, cargo-deny, exit codes, swarm route) and `tests/test_fixtures.rs`, scripts, `.gitignore` and `vendor/` change in B01. HK-12 may raise new BUG units; the OWNER slots them (default: B11 tail).

Source of the HK-12 slotting (D-621, OWNER, 2026-11-17): BUG-56..61 are in B02 as rows 1 and 1b above (totals now 176 units, 312 confirmed bug rows). D-622: `docs/audit/files/tools/rpcdiff/report.py.md` is not written and is not a T180 output.

Optional, only if the OWNER reads PD-1 as "explicit dependencies only" (needs a ruling, not assumed here): UNS-17b/UNS-26 (after 43d), UNS-21/22/24 (after UNS-00), RW-02 (no deps), RW-01 (after 50a), RW-30 (after HK-08) are file-disjoint fillers for idle cells in steps 2-11.

## 3. Gotchas for parallel tracks

1. **W units and hot files.** Two in-flight units never share a file. Before starting a unit, its COORD lists the unit's files (unit file `Where` plus compiler ripples) and checks them against the other tracks' in-flight units (write them to `target/sched/inflight-<track>.txt`). Ripple-prone units (API changes: BUG-15b/31/44/41, UNS-03/04, RW-08/17/19) are W or serialized above. UNS-04's `.get()` sites include "dyn mediators": confirm its list before step 14 C starts UNS-17b.
2. **Scripts and gates change under you.** B01 (HK-04/05/06, UNS-00), B02 (HK-07/08/10), RS-16 and HK-13 edit gate scripts. A track gates with the scripts of its worktree base; rebase onto `port` before the final gate run of each unit, so the integrated commit passed the current gates.
3. **Docker gate collisions.** `scripts/disk-compat.sh` uses the fixed network `diskcompat-net` and `scripts/difftest-peer.sh` the fixed container `u9b-cpp`: one run of each machine-wide (lock dirs `target/gk.lock`, `target/gpe.lock`). `scripts/swarm.sh` needs a distinct `PROJ=` per track (e.g. `PROJ=swA`); `rpc-diff.sh` is per-PID safe.
4. **Heavy quota.** Machine limit 4 cargo/docker runs at once: give each track COORD quota 1, plus one shared GDC token (`target/gdc.lock`). Batch-end `docker-ci.sh` (both platforms, often NO_CACHE) holds the token; never two GDCs at once. Worktree target dirs (`target/wt/<unit>/target/linux`) are several GB each: delete finished worktrees' build dirs by explicit path.
5. **Cargo.toml / Cargo.lock / vendor/.** Crate-adopting units (UNS-21..25, UNS-26, RW-08, RW-09, RW-24, RW-25, RW-31b..f, DC-04) are never in flight on two tracks at once; rebase, `cargo vendor`, and integrate under the port lock; the next adopter starts from the new lock file.
6. **Records.** DECISIONS/DEVIATIONS/UPSTREAM_BUGS/LEDGER only inside the port lock; on append conflict keep both. Give each track its own D- block (OWNER assigns, e.g. A D-9xx, B D-10xx, C D-11xx) and DEV-row ids per module (unique). devcheck must pass after each merge, not only per track.
7. **ci-logs names.** Units write `ci-logs/<gate>-audit-<unit>.log`; default names such as `ci-logs/swarm-p4-<scenario>.log` collide across tracks: pass the unit tag (or rename) before committing.
8. **Test-count gate (G0: passed ≥ previous).** "Previous" is `port` HEAD at integration, not the track's base: re-run G0 after rebase.
9. **FX (`tests/test_fixtures.rs`).** Edited by HK-02 (B01), BUG-50c, UNS-16, RW-29, RS-17: never concurrent with each other; RW-29 and RS-17 alone.
10. **PD-8 count-unsafe exceptions** (BUG-15b, BUG-55a/b/c) grow counts; other tracks compare against `port` HEAD after rebase, not their base.
11. **Batch split.** A batch run as cells (B04a/b/c etc.) is done, and gets its GDC, only when its last cell is integrated; the OWNER tracks that in `handover/`.
