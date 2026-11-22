True at `port` 18ad6163 (D-19020: B79 on port; A78+A78P assembled, landing; C61 in cell C77; B81 in flight).

# Audit schedule 4: state, owed items, cells to the end (COORD 80, 2026-11-20)

Replaces schedule-3.md (stale). Sources, newest wins: `git log port`, DECISIONS D-693..D-699, D-19000..D-19020, COORD rows D-7500..D-8599, handover/coord-61..79 (no coord-77, coord-78 yet), `docs/audit/PLAN-units-*.md` on `port` and on branches A78, C61, C77-B84, `docs/audit/batches/*`, `target/sched/inflight-*.txt`.
Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`. W = wide. Every code cell: G0 + full `scripts/asan.sh test` rc 0 on its final head (D-692) besides the gates named.
"Gated" = gated, not on `port`: A78+A78P (branch A78, D-19012, D-19015, D-19018: integrates next, one G0 + one full ASan on the combined head) and C61 with BUG-84, HK-28 (cell C77, D-19007, D-19019). B81 (COORD 81, D-19020) is in flight: HK-25, HK-26, HK-27, PORT-02d..g.

## 1. Totals
Units: schedule-3's 203 + HK-20..28 with HK-22b (10) + BUG-79..85 with BUG-80b (8) + RW-15d, RW-15e (2) + PORT-02 counted as PORT-02a..h (8 replace 1: +7) = 230. HK-20a..e are parts of HK-20. RW-17b (proposed, D-6931) not counted (§5).
Total (D-19027): 233 units = the 230 above + RW-15f, BUG-86, UNS-06b. Cell A85 (COORD 83): RS-03 + BUG-86 + RW-27 add + BUG-54 rest; next track A cell: RW-15f + UNS-09b rest after BUG-83 (C84) is on `port`, then RW-19; UNS-09b rest moves to the RW-15f cell (D-19027).

| Category | Units | Done | Closed as split (successor) | Partial | Gated, not on port | Open |
|---|---|---|---|---|---|---|
| HK (incl. UNS-00) | 30 | 24 (01..21, 23, 24, UNS-00) | 1 (22 → 22b) | 0 | 1 (28) | 4 (22b; 25, 26, 27 in B81) |
| BUG | 96 | 93 (all but 83..85) | 0 | 0 | 2 (84 C77; 85 records, A78) | 1 (83) |
| UNS | 30 | 24 | 1 (15 → DC-04, stdout part, D-19020) | 3 (07, 09b, 19) | 1 (18, A78) | 1 (03) |
| RW | 42 | 26 | 2 (15b → 15c, 15c → 15d) | 1 (15a) | 5 (15d, 22 on A78; 25, 31a, 31b on C61) | 8 (01, 15e, 19, 29, 31c, 31d, 31e, 31f) |
| RS | 17 | 8 (07..11, 13, 14, 16) | 0 | 0 | 0 | 9 (01..06, 12, 15, 17) |
| DC | 5 | 0 | 0 | 0 | 0 | 5 |
| PORT | 10 | 1 (32, closed without lane) | 0 | 1 (01) | 2 (02a, 02b, A78P) | 6 (02c, 02h; 02d..g in B81) |

**All 230: done 176, closed as split 4, partial 5, gated not on port 11, open 34 (7 of them in flight in B81). Check: 176 + 4 + 5 + 11 + 34 = 230.**
Done since schedule-3: HK-20, 21, 23, 24; BUG-73, 78, 79, 80, 80b, 81, 82; UNS-17a; RW-13b, 17, 18, 20; RS-07..11, 13, 14, 16. RW-15d becomes "closed as split → RW-15e" and UNS-18 "closed as split → RW-19, RW-21" when A78 lands (D-19013). Unsafe on `port` 1826 (D-19020); A78 gate 1856 (base before B79), C61 round-3 head 1783 (D-19019).

## 2. Units not done
| Unit | Status | Left (source) | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|---|---|
| HK-22b | open | timer_test timing assertion; pkg:difftest rc 101 unexplained (D-19006) | C61 | tests/timer_test.rs, scripts/asan.sh | | S |
| HK-25 | open, in B81 | G0 name check loses rw06 golden on stderr interleave (D-19014) | – | scripts/test-names.py (new), tools/test-names/ | | S |
| HK-26 | open, in B81 | u7-dht-rs-to-rs addroute.py DNS race at stack start (D-19016) | – | tools/swarm/addroute.py, stack start | | S |
| HK-27 | open, in B81 | ut_udp.sh launch aligned to 10 s phase (D-19017) | – | ut_udp.sh, ut_udp.py | | S |
| HK-28 | gated (C77 step 2) | rw13a reject test waits on condition, scaled deadline, asserts unchanged; port vs head rate compare (D-19019) | C61 | S test module (rw13a) | | S |
| BUG-83 | open | handshake timeout frees its running timer closure; defer drop (D-19008, D-8121) | C61 (timer_ev.rs) | handshake.rs, timer_ev.rs | | M |
| BUG-84 | gated (C77-B84, fix+test+records D-8305) | rebase onto `port` after C61; gate record; then 100 rw13a runs on `port` (D-19007) | C61 | session_thread.rs, tests/bug84_regress.rs | | S |
| BUG-85 | gated (A78-B85 records, D-8450) | none: records only (D-19014) | A78 lands | UPSTREAM_BUGS, DEVIATIONS variant_json.017, tests/bug85_regress.rs | | S |
| BUG-86 | open (opened D-19027) | use after free when a ratio-limit, idle-limit or completeness callback calls `tr_torrentRemove` (torrent.rs:3916, :6549ff, :2824); re-resolve the torrent by id after each callback; ASan regression in the Linux container (D-19027) | – | torrent.rs, peer_mgr.rs, session.rs callers | | M |
| UNS-03 | open | retire OutputIt/format_to_n: 41 OutputIt + 48 format_to_n hits; tr_urlPercentEncode (UNS-14 rest) | – | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-07 rest | partial (A59, D-6511) | `tr_torrents` Box, session param on start/stop/init/set_location, rename void* | RW-15e, RW-19 | T, S, PM, PMsg | | M |
| UNS-09b rest | partial (D-5801) | back-pointers (→ RW-15e item 6, D-19013), ctor into_raw, new_cyclic, AddPex/GetNextRequests signatures | RW-15e | PMsg, peer_io.rs, variant.rs, PM, T | | M |
| UNS-18 rest | gated (A78) | left-over sites → RW-19, RW-21 (D-19013) | A78 lands | R, S, api_compat.rs | | M |
| UNS-19 rest | partial (B54, D-6040) | daemon.rs raw receivers, libevent, FILE*, CtorGuard | RW-25 (C61) | crates/daemon/src/daemon.rs | | S |
| UNS-06b | open (D-19027) | web.rs and webseed.rs rests of UNS-06: `tr_web::create` Option, FetchResponse user_data and 4-arg new, `tr_webGetResponseStr` `*const c_char`, webseed task raw pointer; cell B89 (D-19027) | UNS-06 (done) | web.rs, webseed.rs | | S |
| RW-01 | open | `tr_strbuf<N>`, `c_str() -> &CStr`, one append; ~40 c_str users | UNS-03, UNS-07/19 rests | tr_strbuf.rs + ~51 files (S, T, R, RS, FX) | W | M |
| RW-15a | partial by design (B64, D-7000) | `tr_swarm` tor/manager back-pointers = RW-15e item 6 (A78 plan) | RW-15e | PM, T | | L |
| RW-15d | gated (A78, D-8410), closed as split → RW-15e (D-19013) | none on its own | A78 lands | PM | | L |
| RW-15e | open (entry on A78 only) | bandwidth/reconnect/rechoke pulses by `&mut`; facade GetNextRequests, GetStats, AddPex/AddTorrent; callback type; back-pointers; on_handshake_done after BUG-83 | A78 lands, C61 (session_modes.rs), BUG-83 for on_handshake_done | PM, PMsg, webseed.rs, T, S (lines), tools/difftest/.../session_modes.rs | | L (opus) |
| RW-15f | open (entry on A82 plan, D-8821; D-19027) | rest of RW-15e: handshake mediator as its own object, make_new_peer_connections and AddIncoming by `&mut`, AddTorrent, AddPex, GetNextRequests, PeerSink, reconnect pulse, GetStats (D-19027) | RW-15e, BUG-83 (C84, on port) | PM, PMsg, webseed.rs, T | | L (opus) |
| RW-19 | open | session construction; takes RW-17 raw `unsafe fn` (34) and sess_set!/get! (D-6931), RW-18 receivers + set_blocklist_enabled (D-19008), announcer upkeep/onAnnounceDone/onScrapeDone + `announcer_udp_mediator_` (D-19011, D-19020), RW-22 Notify + UNS-18 rpcimpl sites (D-19013), BUG-11c rest | RW-15e; A78 | S, announcer.rs, R, PM (~3736) | W | L |
| RW-22 | gated (A78, D-8420) | done as designed (D-19013) | A78 lands | R | | L |
| RW-25 | gated (C61) | integrate via C77 (sigfd check D-698, timer margin, 4th rebase, D-19007, D-19018) | C77 | crates/daemon/src/{daemon,daemon_posix}.rs | | M |
| RW-29 | open | std fs/env helpers → Result, one wait_until, notifier Condvar; 48 unsafe | – | FX (every test imports it: run alone on FX) | W | M |
| RW-31a, RW-31b | gated (C61) | integrate via C77 (D-19007, D-19018, D-19019) | C77 | sys_net, net, RS, S, tr_udp, tr_lpd, peer_socket, timer_ev, timer, utils_ev, session_thread, CG | | S, L |
| RW-31c | open, NO-GO | inotify via rustix; listener and peer_io on mio | C61; PD-7 GO | watchdir_inotify.rs, S 4476-4516, peer_io.rs | | L |
| RW-31d | open, NO-GO, test-first (D-697) | migrate evhttp-path tests, pass on evhttp, then responder passes unmodified | C61; PD-7 GO | RS (~57 libevent calls), new tests | | L |
| RW-31e | open, NO-GO | signals on signal-hook-mio | C61 (RW-25, RW-31b); PD-7 GO | daemon.rs, daemon_posix.rs | | M |
| RW-31f | open, NO-GO | mio::Poll driver, drop evthread, tr-libevent-sys; SESSION-B13 lock callbacks (BUG-15a rest, D-6931) | RW-31c, d, e | session_thread.rs, shim/conc.rs, CG, crates/tr-libevent-sys | | L |
| RS-01 | open | lint hygiene | category 3 done (after UNS units) | every crate root, gen_mods | W | M |
| RS-02 | open | peer-mgr rustification | RW-15e | PM, wishlist tests | | M |
| RS-03 | open | peer-wire | – | peer_io.rs, PMsg, peer wire files | | M |
| RS-04 | open | torrent | – (after RW-19/UNS-07 hold T) | T, torrent tests | | M |
| RS-05 | open | session | RW-19 | S, session/settings tests | | M |
| RS-06 | open | rpc; + RS-07 skip `-1` → Option at RPC (coord-65) | A78 (RW-22) | R, RS, api_compat.rs, rpc tests | | M |
| RS-12 | open | dht-udp leftovers | RW-31f | lib_dht.rs, tr_lpd.rs, udp | | M |
| RS-15 | open | utils/daemon leftovers | C61 (RW-25) | utils.rs, crates/daemon/* | | M |
| RS-17 | open | test DRY; takes 4 test-body leaks (D-19010), zeroTorrentInit, BUG-06 raw fds | RS-02..15 | all tests | W | M |
| DC-01..05 | open | 01 log; 02 internal dead code; 03 public API (+RS skips, BUG-49 wrappers, BUG-17 items); 04 sys crates + UNS-15 stdout (D-19020 acceptance); 05 final verification | chain; all RS | removal log; crates; transmission.rs; sys crates (CG); final | 02, 03: W | M, M, M, S, M |
| PORT-01 rest | partial | blocklist.rs:1023,1091; shim/fmt.rs:291,310 | UNS-03 (fmt.rs) | blocklist.rs, shim/fmt.rs | | S |
| PORT-02a, 02b | gated (A78P, D-19015) | none: lands with A78 | A78 lands | utils.rs, port_forwarding_natpmp.rs | | S, M |
| PORT-02c | open | evutil text helpers, sockets, timer/fd-watch (Bridge has no 1:1 map: reason or OWNER ask) | C61 layout | net.rs, sys_net.rs, timer_ev.rs, net_test, timer_test | | M/S/L |
| PORT-02d, e, f, g | open, in B81 | libpsl, crc32c, rapidjson, utfcpp: C lines + library tests (D-19020) | – | web_utils.rs, crypto_utils.rs, shim/rapidjson.rs, shim/utf8.rs | | M, S, L, S |
| PORT-02h | open, no entry | own-design shims (fast_float, wide-integer, fmt, small, random): their library tests migrated, pass unmodified, or a crate swap (D-698) | – | shim/* named files, new tests | | M |

Entries to write (none written here): HK-25, HK-28 (PLAN-units-hk); PORT-02h (PLAN-units-rustify-dc); RW-19 adds of D-19008, D-19011/D-8502, D-19020; DC-04 add of the UNS-15 stdout part (D-19020); HK-22 status "split → HK-22b"; RW-17b if the OWNER keeps it. On branches, land with their cell: BUG-84 (C77-B84), BUG-85, RW-15e, RW-15d/RW-22/UNS-18 status (A78), RW-25/31a/31b status (C61).

## 3. Owed items that are not units (open only)
| Kind | Item | Source |
|---|---|---|
| run | C61: 4th rebase, G0, full ASan, GPe, GRPC, hang loops; sigfd_is_closed_once check; RW31 timer margin | D-19007, D-19018, D-19019 |
| run | rw13a failure rate on `port` vs C61 head (higher on head = hold C61 for a ruling) | D-19019 |
| run | 100 rw13a runs on `port` after BUG-84 | D-19007 |
| run | A78+A78P assembly: one G0, one full ASan on the combined head (A78 at 3168eb46 lacks e72b18b4, 18ad6163: docs only) | D-19015, D-19018 |
| run | Checkpoint docker-ci both platforms + amd64-tests: A73, A75, B79 landed since b6458e0c | D-649, D-677, D-19006 |
| run | User: real-torrent acceptance, 72 h soak, RW-30 default-path run; native x86_64 SpawnAsync* (NOSKIP=1) | D-661, D-665, D-677 |
| record | HK-20c: DEV row for `run_n` 3 under Miri (count stays, D-699 d) | PLAN-units-hk:111, D-699 |
| record | PLAN-units-unsafe status lines of UNS-06, 14, 16 still say partial (counted done, rests below) | UNS worker check |
| record | RS-skipped lists to the user (B67 66 rows; B65 list not seen) | D-691, D-7102 |
| record | `tools/u10d/Cargo.lock` stale; regenerate in the last Cargo-changing cell (C61 or DC-04) | D-689 |
| record | `docs/upstream-watch/worklist-4.1.x.md` stale; dht_test.rs:962, :1337 stale comments | upstream-watch.md, coord-71 |
| record | Cleanup of C61*, A78*, A78P*, C77-*, B81* worktrees and branches at their wave ends; target/wt/B31, heavyB.lock | coord-61, D-685 |
| evidence | Miri gaps: BUG-38, 39, 43a, 43b (FFI); RW-15a/webseed/peer_mgr session tests stop at fcntl 0x25; B65/B67/A73 paths no Miri; BUG-74 ASan-only | D-2304, D-689, coord-68 |
| evidence | No GR: BUG-02, 04, 14, 20, 21, 27, 28, 41, 43c, 65; DHT-UDP-B7 log | schedule-3 §3 |
| evidence | BUG-09 per-phase timeout counter; shellcheck not installed; HK-13 rotation offline only | D-4140, D-2104 |
| evidence | 57 unclassified GL rows; RW-08 lows (tr_dht.rs:637, net_test 127/128 rows) | coord-51, coord-58 |
| evidence | SessionTest_sessionIdValueSurvivesExpiry flake once under ASan; bug21 set_password log test with 4 threads (BUG-69 log race, no home) | coord-61, coord-63, D-6931 |
| evidence | Stack dump before a hung test is killed (harness) | coord-63, D-6941 |
| deferred | Rests with homes: BUG-15a SESSION-B13 → RW-31f; BUG-11c, BUG-13 → RW-15e/RW-19; BUG-17, BUG-49, BUG-50c SHIM-B16, x509/ToBuf → DC; BUG-53 libpsl link test after PORT-02d | D-6931, D-683, schedule-3 §3 |
| deferred | Rests, no unit yet: RW-10 (Fetch liveness, no Miri), RW-12 (this_ptr, Box raw), RW-24 (Opt enum, send_request Result), RW-07 (Handler__Context, line-check `//@`, MIRI_TREE=0), B31 (key interning, quark c_str), UNS-05 `+ Send`, UNS-11/14/16 rests, RS-08..11 skips → DC-03, peer_io did_write_wrapper unwrap | coord-45..65 |
| deferred | Lows: HK-19 (--inlining=false, no manifest), HK-21b first snapshot, HK-23 retry overwrite + rc 0 on mid-record crash, HK-24 recv without timeout; UB-rpc_server-001 c_str dangle; rw10 WsGuard after start_webseed | coord-73, 74, 76 |
| tell user | Denials: C69 globbed `docker rm -f` (D-19007); B74 `git commit --no-verify -C 10af6ee7` (D-19009); older list of schedule-3 §3 (report.py.md, rsync, root-owned A11 dir, nohup, inflight-C edit, DEVIATIONS edit) | D-19007, D-19009 |
| tell user | Slips: B74 load 139/104 (D-19006); two branches deleted in one command (D-19002); host crash reports from HK-23 drivers (D-19004); earlier slips D-673, D-676, D-679 | as listed |
| tell user | BUG-85 wire parity (D-19014); D-045 stdout ruling → DC-04 (D-19020); 2 baseline tests removed with shim/global.rs (D-699 b); 8 Co-Authored-By commits (D-681) | as listed |
| tell user | Final report: unsafe grep count beside macro-hidden and moved counts; DNS on getaddrinfo; PD-7 and RW-31d test-first; `ci-logs/asan-p4.log` modified in main checkout; Docker tags :arm64/:amd64 | D-685, D-682, D-697, coord-67 |

## 4. Cells
Rule: deps on `port`, file lists disjoint from in-flight lists (D-643; same-file only by OWNER ruling, D-647). Marks: [C61] needs C61 on `port`; [PD-7] needs the OWNER/user GO; [ALONE] no other code cell beside it (scripts/docs only).

| Step | Track A | Track B | Track C |
|---|---|---|---|
| 1 now | A78+A78P land (combined G0 + ASan) | B81 (in flight): HK-25, 26, 27, PORT-02d..g | C77: C61 4th rebase and land, HK-28, BUG-84, 100 rw13a runs |
| 2 | A82 [C61]: RW-15e (+ RW-15a rest; on_handshake_done after C84 hands BUG-83) | B83 [C61]: RS-06 + RS-07 RPC skip + RW-21 adds of D-19013 | C84 [C61]: BUG-83, HK-22b, PORT-02c |
| 3 | A85: RS-03 + UNS-09b rest | B86: UNS-03 W + PORT-01 rest | C87 [C61][PD-7 for 31e]: UNS-19 rest, RW-31e, RS-15 daemon part |
| 4 | A88: RW-19 W, then UNS-07 rest | B89: RW-29 W (FX) + HK-20c row | C90 [PD-7]: RW-31d test-first (D-697) |
| 5 | RW-01 W [ALONE] | – | – |
| 6 | A91: RS-02 + RS-04 | B92: RS-15 utils part + PORT-02h | C93 [PD-7]: RW-31c, then RW-31f, then RS-12 |
| 7 | A94: RS-05 (after C93 hands S) | – | – |
| 8 | RS-01 W [ALONE] | | |
| 9 | RS-17 W [ALONE] | | |
| 10 | DC-01 → DC-02 W [ALONE] → DC-03 W [ALONE] → DC-04 (+UNS-15 stdout) → DC-05 | | |

Files, disjointness, gates (step order; re-check every list with `cargo check` before publishing it):
| Cell | Files | Why disjoint from its neighbours | Gates named |
|---|---|---|---|
| A82 | PM, PMsg, webseed.rs, T, resume.rs, S (lines), difftest session_modes.rs, tests/rw15*_regress.rs | B83 holds R, RS, api_compat; C84 holds handshake.rs, timer_ev.rs, net.rs, sys_net.rs | as RW-15a: GS all, GRPC peers/peersFrom, tr_peer_info_test, torrents_test, trace-log diff |
| B83 | R, RS, api_compat.rs, tests/rpc_test.rs, api_compat_test.rs | no PM/T/handshake/timer/net file | GRPC byte-equal, rpc_test, api_compat_test |
| C84 | handshake.rs, timer_ev.rs, net.rs, sys_net.rs, tests/{handshake,timer,net}_test.rs, new tests/port02c_*.rs, scripts/asan.sh | no PM/R/RS file | G0, full ASan; PORT-02 acceptance (C lines, library tests); timer_test |
| A85 | peer_io.rs, PMsg, peer wire files, variant.rs (UNS-09b lines) | B86 touches PM and webseed (UNS-03); A85 takes PM lines only after B86 hands PM; C87 daemon only | GPe, GS |
| B86 | shim/iter.rs, shim/fmt.rs, net.rs, web_utils.rs, webseed.rs, announcer_http.rs, R, PM, show.rs, remote.rs, utils.rs, blocklist.rs | A85 peer_io/PMsg/variant; C87 crates/daemon only | G0, GP, GL, GRPC; PORT-01 64-bit tests |
| C87 | crates/daemon/src/{daemon,daemon_posix}.rs, daemon tests | daemon crate only | G0, GL lib-remote, utils binary tests, GDC smoke (SIGTERM, SIGHUP) |
| A88 | S, announcer.rs, R, PM (~3736), T (UNS-07), session tests | B89 holds FX only (forced test lines listed first); C90 holds RS + new tests | full suite, GS, GDC, Miri on new parts; UNS-07: GS u8-move/verify, GRPC, GK |
| B89 | FX, forced test call lines | FX alone (plan: run alone on FX) | whole libtransmission suite |
| C90 | RS, new tests/rw31d_*.rs | A88 does not edit RS (RW-22 Notify sits in R) | GRPC incl. HTTP corpus, GW, GDC smoke |
| RW-01 | tr_strbuf.rs + ~51 files | alone | strbuf_test, GL |
| A91 | PM, T, their tests | B92 utils.rs, shim/*; C93 watchdir_inotify, S lines, peer_io, session_thread, shim/conc, CG | GS, GRPC, wishlist tests, torrent tests |
| B92 | utils.rs, shim/{fast_float,wide,fmt,small,random}, new tests | see A91 | GL lib-remote, utils tests; PORT-02 acceptance |
| C93 | watchdir_inotify.rs, S (4476-4516), peer_io.rs, session_thread.rs, shim/conc.rs, CG, tr-libevent-sys, lib_dht.rs, tr_lpd.rs | see A91 | 31c: GS u8-watch, GPe, watchdir_test; 31f: full G-set with GDC NO_CACHE; RS-12: GS u7, GL dht |
| A94 | S, session/settings tests | after C93 | GRPC, session_test, settings_test, GDC smoke |
| RS-01, RS-17, DC-02, DC-03 | every crate / all tests | alone | RS-01: G0, GRPC, GS; RS-17: G0 names identical; DC-02/03: G0, GP, GL, GPe, GRPC, GK, GS, GW |
| DC-04, DC-05 | sys crates (CG), stdout shim; final | after DC-03 | DC-04: G0, GDC + D-19020 byte diffs (file, pipe); DC-05: full set, Miri SB/TB vs HK-10 |

Without PD-7: C87 does UNS-19 rest + RS-15 daemon part only; C90, C93 and RS-12 wait; RW-01, RS-01, RS-17 and DC still run (RS-12, RW-31f stay open at DC).
Checkpoint docker-ci (D-649) + `scripts/amd64-tests.sh` whenever a track idles and three cells landed since the last.
Final steps: full verification of `port` (V66 form: G0 twice, full ASan, GP, GL, GPe, GRPC, GK, GS, GW, GA, Miri SB/TB); `ALLOW_PRODUCT_TAG=1 NO_CACHE=1 scripts/docker-ci.sh` (product image; HK-36) on arm64 and amd64, then `scripts/amd64-tests.sh`; image rebuild `rusty-transmission/transmission:latest`; clean-up (worktrees, branches, per-cell images, stale locks by the OWNER/user); user runs real-torrent acceptance and the 72 h soak.

## 5. Open questions for the OWNER
1. PD-7 GO for RW-31c..f once C61 is on `port` (blocks C87's RW-31e, C90, C93, RS-12).
2. PORT-02c timer/fd-watch rows: Bridge has no 1:1 map to event.c; record a reason, or rewrite regress.c cases?
3. PORT-02h has no entry: confirm scope (fast_float, wide-integer, fmt, small, random) and cell B92.
4. RW-17b (D-6931): a unit, or folded into RW-19?
5. RW-15a: close as split → RW-15e (back-pointers are RW-15e item 6)?
6. RW-21 adds of D-19013 (`*const [u8]` fields in R) on a done unit: into B83 (proposed) or RW-19?
7. UNS-03 (W) crosses PM, R, net, webseed: run as scheduled (B86 holds them; A85 waits for PM), or a D-647 line ruling?
8. BUG-54 entry has no status line (counted done since schedule-2): confirm.
9. UNS-06, 14, 16 plan lines say partial; confirm "done, rests owed" and who updates the lines.
10. Docker tags :arm64/:amd64, target/wt/B31, heavyB.lock: remove in the final clean-up?
