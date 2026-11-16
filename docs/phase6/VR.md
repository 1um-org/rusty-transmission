# Phase 6 VR: verification (Z5 exit)

Verification of `port` at 9aaf6a4 (source-identical at 084554e: no change under `crates/`, `tools/`, `scripts/`, `upstream`).

## VR-1

Worker VR-1, main tree, serial, each script under `perl -e 'alarm shift; exec @ARGV'`. Logs `ci-logs/<name>-p6-VR.log`. Nothing pushed, `scripts/` and `docs/upstream-watch/` not edited, no soak or miri/asan directories touched. Tracked `ci-logs/*-p4*` files were rewritten by the scripts and are left unstaged (not part of this commit).

| Check | Result | Key numbers | Log |
|---|---|---|---|
| `scripts/ci.sh` (alarm 5400) | PASS, rc 0, `CI PASSED` | tests 836 passed / 0 failed / 14 ignored (sum of 60 `test result` lines; I4 expected 836/0/14). count-unsafe TOTAL unsafe=3830 SAFETY=3820, no MISSING lines. fmt, build, clippy, line-check passed inside the gate. | `ci-logs/ci-p6-VR.log` |
| devcheck (`python3 -I tools/devcheck/devcheck.py <main tree>`) | PASS | `checked 1483 DEV rows, 164 WITHDRAWN, active 1319, findings 0` | `ci-logs/devcheck-p6-VR.log` |
| release build (`scripts/dev.sh cargo build --release -p daemon -p utils`, alarm 1800) | PASS, rc 0 | `target/linux/release/transmission-daemon` rebuilt | `ci-logs/build-release-p6-VR.log` |
| `scripts/difftest-parsers.sh` (alarm 1800) | PASS, rc 0 (script), but metainfo differs from I3 | benc 0/2531, magnet 0/2492 differ. json 12/2590 vs stock reference (8 reference crashes, 3 classes), 8/2590 with `-ffp-contract=off` (1 class), as in I3. **metainfo 49/2579 differ** vs stock (15 classes; I3 had 0/2579). Rust debug vs release: json 15, metainfo 23. See note 1. | `ci-logs/difftest-parsers-p6-VR.log` |
| `scripts/difftest-lib.sh` (alarm 3600) | PASS, rc 0 | 31212 driver-mode cases in 14 modes, 0 differ, 0 unclassified. show 442/442, create 20/20, edit 21/21 agree. remote 580 runs: 577 agree, 3 differ, all class A-low `list-tie-order` (accepted, U9c). | `ci-logs/difftest-lib-p6-VR.log` |
| `scripts/difftest-peer.sh` (alarm 3600) | PASS, rc 0 | 21455 inputs over 8 modes, 0 differ, 0 crash/hang | `ci-logs/difftest-peer-p6-VR.log` |
| `scripts/rpc-diff.sh` (4 batches of 12/10/11/6 groups, then `report`, alarm 900 each) | PASS, rc 0 | 2944 requests, 2925 identical, 19 differ, 3 distinct kinds. Same 19 as I2/I3: body-text 9 (`d163-torrent-1e{57,100,308}-stop/-close`, UB-rpc-402); transport 8 (`protocol.0086`/`.0092` batch-empty, UB-rpc-401, 2; `hang-alt_speed_time_end-1`/`-60`, UB-rpc-400, 6); value 2 (`malformed.0029`/`.0042`, known from Phase 4 U3 6.1). `docs/phase6/uf.md` lists no rpc-diff differences. **Unexpected: none.** | `ci-logs/rpc-diff-p6-VR-b{1,2,3,4}.log`, `ci-logs/rpc-diff-report-p6-VR.log` (report: `ci-logs/rpc-diff-p4.log`) |
| `scripts/disk-compat.sh all` (alarm 1800) | PASS, rc 0 | 18 scenario runs rc 0; 0 failed view calls in every stage. 57 file pairs and 42 view values differ, as in I1b and I3. Stdout identical to `ci-logs/disk-compat-p6-I1b.log` after stripping timestamps. | `ci-logs/disk-compat-p6-VR.log` |

### Notes

1. **difftest-parsers metainfo (49 differing records).** All 49 inputs in the differing records carry a `piece length` outside `1..=u32::MAX` (checked on the corpus files in `target/difftest/corpus/metainfo`). This is the U-F fix (`torrent_metainfo.013`, `docs/phase6/uf.md`), which is in `port` since I4 and explains why I3's 0/2579 no longer holds. Breakdown: 11 records are C++ OK / Rust ERR (the case `docs/phase6/uf.md` describes). The other 38 are ERR on both sides with a different error text or code, because the Rust port now rejects the bad piece length first with `invalid 'piece length': N`. The uf.md text predicted only the first kind, so the count is wider than documented. Not classed as unexpected here, but it should be recorded against `torrent_metainfo.013` for the integrator.
2. The corpus has no magnet with `ws=` webseeds, so the expected `torrent_magnet.108` (url-list) difference is not exercised: magnet 0/2492 differ.
3. The rpc-diff report rewrote `ci-logs/rpc-diff-p4.log` and `rpc-diff-p4-results.json` (script behaviour, tracked files, not committed).

### Unexpected differences

- rpc-diff: none.
- difftest-parsers metainfo: not unexpected (U-F family), but wider than uf.md describes (note 1).

## VR-3

Worker VR-3, main tree, serial (one swarm scenario per call, no background shells). Binary check first: `target/linux/release/transmission-daemon` (mtime 2026-11-16 13:54:49) is newer than every file under `crates/` and than the last source commit (84a83e5, 13:48:32), so no rebuild. Swarm with `PROJ=p6vr LOG_SUFFIX=-p6-VR`. Nothing pushed, `scripts/` and `docs/upstream-watch/` not edited, `soaklong`, `soak-*`, `target/soak-long`, `ci-logs/soak-long/` and the miri/asan target dirs not touched.

Swarm, 15 of 15 PASS (rounds and passed counts from the RESULT lines). The `udp-route` value is from each log header: auto (0 for non-tracker/utp/udp/dht/lpd names, 1 for tracker-smoke*, utp*, lpd*, dht*), then `SWARM_ROUTE=1` forced for the u7 set (D-611).

| Scenario | udp-route | Result | Rounds | Log | I3 (for comparison) |
|---|---|---|---|---|---|
| `rs-to-ref` | 0 | PASS | 5/5 | `ci-logs/swarm-p4-rs-to-ref-p6-VR.log` | PASS 5/5 |
| `ref-to-rs` | 0 | PASS | 5/5 | `ci-logs/swarm-p4-ref-to-rs-p6-VR.log` | PASS 5/5 |
| `tracker-smoke` | 1 | PASS | 2/2 | `ci-logs/swarm-p4-tracker-smoke-p6-VR.log` | PASS 2/2 |
| `tracker-smoke-utp` | 1 | PASS | 2/2 | `ci-logs/swarm-p4-tracker-smoke-utp-p6-VR.log` | PASS 2/2 |
| `u8-verify` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-verify-p6-VR.log` | PASS 3/3 |
| `u8-speed-up` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-speed-up-p6-VR.log` | PASS 3/3 |
| `u8-speed-down` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-speed-down-p6-VR.log` | PASS 3/3 |
| `u8-blocklist` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-blocklist-p6-VR.log` | not run in I3 |
| `u8-move` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-move-p6-VR.log` | not run in I3 |
| `u8-rename` | 0 | PASS | 3/3 | `ci-logs/swarm-p4-u8-rename-p6-VR.log` | not run in I3 |
| `u7-transport-mixed` | 1 | PASS | 18/18 | `ci-logs/swarm-p4-u7-transport-mixed-p6-VR.log` | FAIL 10/18 (route 0) |
| `u7-lpd-ref-to-rs` | 1 | PASS | 1/1 | `ci-logs/swarm-p4-u7-lpd-ref-to-rs-p6-VR.log` | FAIL 0/1 (route 0) |
| `u7-lpd-rs-to-ref` | 1 | PASS | 1/1 | `ci-logs/swarm-p4-u7-lpd-rs-to-ref-p6-VR.log` | FAIL 0/1 (route 0) |
| `u7-dht-rs-to-ref` | 1 | PASS | 1/1 | `ci-logs/swarm-p4-u7-dht-rs-to-ref-p6-VR.log` | PASS 1/1 |
| `u7-dht-ref-to-rs` | 1 | PASS | 1/1 | `ci-logs/swarm-p4-u7-dht-ref-to-rs-p6-VR.log` | PASS 1/1 |

The three I3 FAILs (`u7-transport-mixed`, `u7-lpd-ref-to-rs`, `u7-lpd-rs-to-ref`) pass here with `SWARM_ROUTE=1`, which matches the D-611 finding (`docs/phase6/I3-swarm-env.md`). The I3 runs were route 0. The route-0 runs were not repeated in VR-3, so the route-0 failure itself is not re-observed here.

`scripts/smoke-webui.sh` (default `PROFILE=debug`, as in I3, under `perl -e 'alarm shift; exec @ARGV'` 3600 s): PASS. 29 checks PASS, 0 FAIL, `SUMMARY: 0 failure(s)`. Log `ci-logs/smoke-webui-p6-VR.log`.

### Failures

None. All 15 swarm scenarios and the web UI smoke passed.

### Notes

1. `scripts/swarm.sh` runs in `PROJ=p6vr`, which is separate from `soaklong`. Each scenario brought its own stack down afterwards.
2. The `u7-*` scenarios were run only with `SWARM_ROUTE=1`, as the task requires.

## VR-2

Worker VR-2, main tree, serial, foreground only. Each miri batch ran under `perl -e 'alarm shift; exec @ARGV'` (580 s), the asan run under the same wrapper (1500 s). Batches that outlived the tool call were waited on with `docker wait` on the run's own container, not with a loop. Miri used `target/linux-nightly` and asan `target/linux-asan` (the script defaults); VR-1's `target/linux` build and the `soaklong*` containers and `soak-*` images were not touched. Nothing pushed, `scripts/` and `docs/upstream-watch/` not edited. The scripts appended to the tracked `ci-logs/miri-p4.log` and `ci-logs/asan-p4.log`; those are left unstaged, as is `target/linux-nightly/miri-results.tsv` (a target file).

### Miri (`scripts/miri.sh <module>`, default Stacked Borrows)

Scope: the 28 modules in `scripts/miri.sh` `DEFAULT_MODULES` (the `docs/phase4/miri-list.md` modules, including `announcer_test`), run in 10 calls of 1 to 3 modules. Every `tests::<module>::` test in `target/linux-nightly/miri-out/all.txt` has a row: 274 tests, 274 rows. Tree Borrows (`MIRI_TREE=1`) was not run. `remove_test` is not on the carried list and was not run.

Totals: 98 clean, 16 UB, 37 timeout (300 s per test), 105 unsupported (`fcntl` and FFI callbacks), 11 ffi (`newlocale`, `localtime`, `inotify_init`), 7 ignored, 0 test-failed.

| Module | Verdict (tests) | Compared with Phase 4 / I1b / I3 |
|---|---|---|
| announcer_udp_test | UB 12 (all at `announcer_udp.rs:1704:33`, "retag from `<wildcard>` for SharedReadWrite"), clean 1 | M-02, known. Phase 4 and I3 also listed `:1703`; this run reports only `:1704`, the same `&mut *self.mediator_` site. No new site. |
| ip_cache_test | UB 1 (`IPCacheTest_onResponseIPQuery`, `ip_cache.rs:827:29`, "not granting access ... strongly protected"), clean 4 | N-01, known. Same test and message as Phase 4 (`:826`, one line moved). |
| web_test | UB 3 (`web.rs:1210:77`, "in-bounds pointer arithmetic failed ... dangling pointer (no provenance)"), clean 0 | F-08, known Miri native-lib artefact (libcurl `curl_version_info` pointer). Same line and message as Phase 4 (`:1210:51`); the column moved when u15 changed the `ver` static to `LazyLock`. |
| dht_test | unsupported 12 (FFI callback) | Not runnable, as in Phase 4 (M-01). |
| handshake_test | unsupported 6 (`fcntl`) | As in I1b. |
| peer_mgr_wishlist_test | clean 6, timeout 35 | Same as Phase 4 U2 (6 clean, 35 timeout). |
| completion_test | clean 15, timeout 1 | Phase 4 UB (`completion_test.rs:56/57`, SharedReadOnly) is gone; fixed by the Mutex-backed cache (completion.001/002, I1b). |
| makemeta_test | clean 13 | Phase 4 UB (`shim/slice.rs:24:5`) gone; UB-makemeta-001/002 fixed in I1b. |
| torrents_test | clean 1, ffi 3 (`newlocale`), unsupported 1 | `invalidArgsAreLogged` (Phase 4 UB at `log.rs:451`, M-11) is clean in this run, as in I1b/I3's clean rows. |
| api_compat_test | clean 3 | Phase 4 UB at `api_compat.rs:1963` (N-03) gone. |
| clients_test | clean 4, timeout 1 | Phase 4 UB (`shim/slice.rs`) gone. |
| session_alt_speeds_test | clean 2, ffi 1 (`localtime`) | As in I1b. |
| torrent_files_test, torrent_queue_test, watchdir_test, rpc_test, session_test, settings_test, resume_test, open_files_test, move_test, rename_test, torrent_test, torrent_metainfo_test, buffer_test, announcer_test, lpd_test, peer_msgs_test | clean, unsupported, ffi or ignored only; no UB | Consistent with the Phase 4 and I1b/I3 classes for the same tests. |

Tests with a new class (not in any earlier row): `peer_mgr_wishlist_test` (mostly timeout, same count as Phase 4), and three P6 additions (`clients_test::Client_phase6_clientForId_truncates_inside_buffer` clean, `torrent_metainfo_test::TorrentMetainfoTest_p6PieceLengthOutOfRangeIsRejected` unsupported, `peer_msgs_test::SessionTest_phase4_ltep_handshake_v_is_static_text` unsupported).

**New UB: no.** Every UB row is at a site already on the Phase 4 list (M-02, N-01, F-08). The Phase 4 UB rows for `completion_test`, `makemeta_test`, `clients_test`, `api_compat_test` and `torrents_test::invalidArgsAreLogged` no longer appear.

Per-test rows: appended to `ci-logs/miri-p6-VR.log` (section "VR-2 per-test rows", the same rows as `target/linux-nightly/miri-results.tsv` lines 819-1092).

### ASan (`scripts/asan.sh smoke`)

**PASS.** Build of daemon, utils and libtransmission with `-Zsanitizer=address` (44 test binaries), then `smoke-webui.sh` against the ASan daemon: all checks PASS, `SUMMARY: 0 failure(s)`, 0 ASan or LSan report files. Log `ci-logs/asan-p6-VR.log`. Wall time about 1 minute.

### Notes

1. Only the default Stacked Borrows mode was run. A Tree Borrows pass (`MIRI_TREE=1`) would be needed to cover the Phase 4 TB-only sites (`ip_cache.rs:719`, `:718` in Phase 4 notes).
2. `asan.sh test` (the per-module sanitizer test run) was not requested and was not run.
