`scripts/real-torrent.sh rusty-transmission/transmission:latest`

Run by the user only, never by agents: it contacts the public network (D-168, D-603).

# Phase 6 handover (Rust improvements)

Branch `port`. Start: baseline tag `port-1to1-baseline` = 31c323b (local only). End: the commit that adds this file. Decisions D-601 to D-613 (`DECISIONS.md`). Per-unit log `handover/phase-6-wip.md`, brief `handover/coord-brief-phase-6.md`, evidence `docs/phase6/`, logs `ci-logs/*-p6-*`. Units ran in worktrees `target/wt/p6-<unit>` (D-602); the main tree was used for integration and VR only.

## 1. Summary

Phase 6 exit (Z1–Z6) is **met**, with the named exceptions listed in section 4. The final `NO_CACHE=1 scripts/docker-ci.sh` passed on both platforms from 153fc27, the last code commit (`docs/phase6/D-final.md`). The user's real-torrent run on the final image PASSED (section 5, D-612). The 72 h soak was stopped early by the user at 6.34 h and collected (section 7, D-613); the multi-day soak on the final image is the user's own post-delivery step. The soak ran a pre-Phase-6 binary and is not part of the exit.

Results in one line each: unsafe (excluding `shim/`) 4274 → 3830; tests 762/0/14 → 836/0/14; `scripts/ci.sh` PASS; all Phase 4 differential suites, swarm (15/15), web UI smoke, Miri (no new UB) and ASan smoke re-run on HEAD with explained differences only; 17 of 19 triaged FIX entries fixed with regression tests, 2 closed by decision (D-604).

The docker-ci run asserts image commit label == HEAD (D-607). Commits after 153fc27 are documentation and logs only (no `crates/`, `Cargo.*`, `docker/`, `Dockerfile`, `scripts/` change), so the image built from 153fc27 is the final code. Re-running docker-ci on a later doc-only HEAD would rebuild the same sources.

## 2. Phase 6 exit status

| Z | Criterion (D-601) | Status | Evidence |
|---|---|---|---|
| Z1 | Every unit of batches 1-3 integrated on `port` with gates G1-G5, or deferred with a reason | **met** (U12 deferred, D-607) | Integrations I1a 4bbdf84, I1b 1f10559, I2 29794dc, I3 988fe40, I4 84a83e5; G3 9758703, 6919565, 220647e, 65cd4eb, dd701c7; D1 094d580; DECISIONS D-604, D-607 |
| Z2 | `unsafe` metric baseline vs final, excl./incl. shim, per module; no module grows; 0 MISSING SAFETY | **met with named exceptions** (D-610) | b6a35f9, ef29fa0, fe5da97; `docs/phase6/Z2-unsafe.md`, `Z2-unsafe.csv`. Growth: `peer_io.rs` +1 production (U5 fix), `torrent_metainfo.rs` +1 production (U-F fix), test-only growth in 4 files. MISSING 0. Funnel modules "concentrated, not removed" |
| Z3 | Carried items: UB-peer_io-001 fixed; `completion.rs` cross-thread Cells fixed; UPSTREAM_BUGS FIX set fixed with tests; Miri with no new UB | **met with exceptions** (section 6, items 9 and 12) | U5 7dcaa82; U6/U6b be8e372..471f57d, bf21654, 471f57d; fix set cf09a31 (`Z3-ub-status.md`, written before U-F), U-F 8025356, U19 7f626c5 (D-609); VR-2 Miri 274 tests, no new UB (Stacked Borrows only) |
| Z4 | `Result` errors, concurrency/API changes, C-library replacement each decided (pilot where done) | **met** | D-605 (`docs/phase6/U11-study.md`, 1b619f8); pilots U16 6af546b, 5071772 (Result for `tr_spawn_async`, `tr_sys_path_get_capacity`; pure-Rust crc32c); U15 f4c00e4, 7a54289; concurrency NO-GO; D-606 (UT, no Rust defect) |
| Z5 | Final VR on HEAD: ci PASS; tests >= baseline, 0 failed, ignored <= baseline; Phase 4 diff suites; `NO_CACHE=1 docker-ci` PASS both arches | **met**: VR-1/2/3 done; final NO_CACHE docker-ci PASS arm64 + amd64 (153fc27) | `docs/phase6/VR.md`, `VR-parsers.md`; `docs/phase6/D-final.md`, `ci-logs/docker-ci-p6-final.log` |
| Z6 | LEDGER/DECISIONS name every module whose 1:1 mapping was dropped; this file written | **met** | Z2 "Upstream markers": 163 marker files before and after, 0 markers dropped; no LEDGER row with `1:1 mapping dropped`; this file |

## 3. What was improved

### 3a. Refactors (unsafe counts from `docs/phase6/Z2-unsafe.md`, final = edbba99 = I4 tree, identical to port 84a83e5 after rebase; excl. shim)

| Unit | Modules | unsafe before → after | Commits (on `port`) | Notes |
|---|---|---|---|---|
| U0a/b/c | (no code) | baseline and inventory | 7a058b7, ae0d7be, 4598f51 | baseline 762/0/14, 4274 unsafe; triage 80 UB entries: 19 FIX, 61 LEAVE |
| U1 | `log.rs`, `tr_getopt.rs` | 42 → 4, 44 → 4 | e5a3149, 50ca1f0 | tr_getopt is a funnel (raw derefs 26 → 4, proxy 61 → 29) |
| U2 | `verify.rs`, `file_piece_map.rs`, `torrent_files.rs` | 31 → 5, 11 → 5, 15 → 4 | 0be402b, 6140c73 | `Locked<VerifyState>`; UB-verify-001 closed later by U19 |
| U3 | `clients.rs`, `values.rs`, `tr_strbuf.rs` | 30 → 3, 12 → 0, 11 → 3 | 0a2d827, 60321d7 | tr_strbuf is a funnel (proxy flat, 14 → 14) |
| U5 | `peer_io.rs` | 54 → 63 (grew) | 7dcaa82, 997bb42 | the UB-peer_io-001 fix (section 3b); +1 production unsafe, D-610 |
| U6 / U6b | `completion.rs` (U6b also `torrent.rs` call sites) | 23 → 3 | be8e372, 2aca940, ff37c68; bf21654, 471f57d | lazy caches Mutex-backed; U6b whole-state lock on `blocks_`/`size_now_`/caches |
| U7 | `variant_benc.rs`, `announcer_http.rs` | 21 → 1, 51 → 11 | 81f32c9, d449709 | announcer_http is a funnel (raw derefs 25 → 0, proxy 43 → 13) |
| U13 | `tr_udp.rs`, `tr_lpd.rs` | 44 → 25, 49 → 23 | efd0c25, 1bf4b81 | libc/libevent calls behind safe wrappers; tr_udp is a funnel |
| U14 | `session_thread.rs`, `torrent_ctor.rs`, `bandwidth.rs` | 28 → 22, 14 → 5, 12 → 7 | b7cf21f, 647152b | session_thread and bandwidth are funnels |
| U15 | `shim::Global` users (utils, values, quark, net, handshake, peer_mse, web, announcer, ...) | crate 3884 → 3829 at f4c00e4 | f4c00e4, 7a54289 | statics → atomics, `LazyLock`, `OnceLock`, leaf `Mutex`; `peer_mgr`/`rpcimpl` statics stay on `UnsafeGlobal` (D-605) |
| U16 | `tr_spawn_async`, `tr_sys_path_get_capacity`, crc32c | pilot (no unsafe target) | 6af546b, 5071772 | `Result` errors pilot; C crc crate kept as test oracle |
| U17 | `variant_json.rs`, `inout.rs` (`file_posix.rs` reverted) | 30 → 3, 18 → 5; file_posix 40 → 40 | dcb8b05 (I3) | file_posix block merging reverted (D-608) |
| U18 | `utils/edit.rs`, `utils/create.rs`, `web_utils.rs` | 31 → 3, 16 → 5, 27 → 9 | 30e6ec1, 08fc4f9 | 74 → 17 in the three; web_utils and create are funnels |
| U19 | `verify.rs` (worker `Drop`) | no count change | 7f626c5 | D-609, section 3b |
| UF | `torrent_metainfo.rs` (+1), `torrent_magnet.rs` | 53 → 54 (+1) | 8025356, 52b7326 | bug fixes, section 3b |
| U12 | `webseed.rs` | **not merged**: 92 → 92 on `port` | branch commit 3c5b4ba (branch deleted) | D-607: its 92 → 27 came from merging `unsafe` blocks per function, not from removing raw-pointer use |
| U11 | (study) | none | 1b619f8 | D-605 |

Unchanged on `port` (Z2 CSV): `torrent.rs` 318, `peer_mgr.rs` 272, `rpcimpl.rs` 117, `peer_msgs.rs` 99, `resume.rs` 83, `webseed.rs` 92. Small changes from unit touches only: `session.rs` 327 → 326, `announcer.rs` 190 → 189, `web.rs` 173 → 170, `handshake.rs` 52 → 48, `net.rs` 114 → 112.

Raw-pointer proxy (`*mut`/`*const`, raw derefs, FFI calls) fell 7459 → 7109 (about 5 %). The keyword count fell 10 %. The gap is the funnel effect of D-608: several modules keep raw pointers behind one accessor. They are flagged "concentrated, not removed" in Z2.

### 3b. Bug fixes (UB-* from `UPSTREAM_BUGS.md`, DEV rows from `DEVIATIONS.md`)

| Bug | Fix | Commit | DEV row | Regression test |
|---|---|---|---|---|
| UB-peer_io-001 (uTP drained not called on pulse read, stall) | `utp_read_drained()` after the pulse-path read; TCP guard test | 7dcaa82, 997bb42 | peer_io.121 | `p6_utp_drained_tests` (peer_io.rs) |
| UB-blocklist-001 | U-A | 92b19b8 | blocklist.101 | `BlocklistTest.p6CidrPrefix32IsASingleAddress` |
| UB-resume-150 | U-A | 92b19b8 | resume.501 | `ResumeTest.p6TimeCheckedEmptyListLoads` |
| UB-session-552 | U-A | 92b19b8 | session.555 | `SessionTest.p6BandwidthGroupLimitsSurviveRestart` |
| UB-inout-001 | U-C | c7ac65f | inout.007 | `P6UcInoutTest.truncated_file_read_reports_error` |
| UB-file_posix-001, -002 | U-C | c7ac65f | file_posix.104, .103 | `uc_copy_fallback_*` (file_posix.rs) |
| UB-rpc-400 (alt-speed minute, hang) | U-B, clamp to 1440 | 4a6ca93, bf35f14 | session_alt_speeds.005 | `p6_alt_speed_time_end_out_of_range_does_not_hang` |
| UB-rpc-401 (empty batch) | U-B | 4a6ca93 | rpcimpl.502 | `P6RpcRegress.empty_batch_calls_back_once_with_invalid_request` |
| UB-rpc-402 (non-finite double) | U-B | 4a6ca93 | variant_json.011 | `p6_json_non_finite_double_is_valid_json` |
| UB-edit-300, UB-edit-301 | U-D | 95605db, 9912161 | edit.270, .271, .272 | `p6_ud_edit.rs` |
| UB-utils-004 | U-D | 95605db | utils.020 | `num_parse_range_int_max_terminates` |
| UB-makemeta-001 (checksum spin), -002 (case-colliding names) | U-E | 2a89d5d, dcb200e | makemeta.300, .301 | `p6_ue_regress.rs` |
| UB-torrent_metainfo-002 (piece length outside 1..=u32::MAX truncated) | U-F, range check (`Int64` handler) | 8025356, 52b7326 | torrent_metainfo.013 | `TorrentMetainfoTest.p6PieceLengthOutOfRangeIsRejected` |
| UB-torrent_magnet-001 (magnet `ws=` webseeds lost) | U-F | 8025356, 52b7326 | torrent_magnet.108 | magnet tests added in 52b7326 |
| Verify-worker use-after-free, not in UPSTREAM_BUGS (port-introduced; R9-5); closes UB-verify-001 (missing join) | U19 `impl Drop` calls `destructor()` | 7f626c5 (D-609) | verify.101 | `verify::p6_worker_tests::dropping_the_worker_waits_for_the_running_verify`; torrent_magnet SIGSEGV 5/30 runs before, 0/30 after |
| Latent races: UB-announce_list-001, UB-crypto_utils_openssl-001, quark runtime table | U15 (atomics, `Mutex`) | f4c00e4, 7a54289 | DEVIATIONS/LEDGER notes (u15.md) | no separate regression test recorded in u15.md |

Not fixed, by decision (D-604): **UB-session-551** (premise wrong: initImpl re-applies the log level, no visible effect, `docs/phase6/ua.md`); **UB-web_utils-001** (not reachable; characterization test in 478b0ef). The other 61 LEAVE entries in `docs/phase6/U0-ub-triage.md` are unchanged (e.g. UB-announcer_udp-001, D-606).

Counts: 17 of the 19 FIX-set entries fixed (15 in U-A..U-E, U5; 2 in U-F), 2 closed by decision. UB-verify-001 is closed by U19 as well.

### 3c. Infrastructure, checks and decisions

- docker-ci (DC, D-607): each image records the git commit and a source-tree hash (Dockerfile labels, `/usr/share/doc/transmission/source-hash.txt`); `scripts/docker-ci.sh` asserts both against HEAD and the working tree and fails with `stale image`. Workspace files are touched before cargo so a stale binary cannot survive. Commits 236c985, d6d2d45 (NO_CACHE PASS both arches at d6d2d45, before I3; `docs/phase6/DC.md`).
- D1 (094d580): docker-ci PASS both platforms covering batches 1-2 (`docs/phase6/D1.md`).
- Tracker analysis (UT, 70481da, D-606): the "IPv4/IPv6 connection failed" lines in the D-603 log are not a Rust defect (`docs/phase6/tracker-announce.md`, `ut.md`).
- Reviews: R1-R13 (`docs/phase6/R*-review.md`), each unit reviewed before integration; R10 (`R10-review.md`) spot-checked unsafe reductions and led to D-608 (funnel rule, file_posix revert).
- Decisions: D-604 (categories p6-fix / p6-refactor, batches 1-2 closed), D-605 (Z4), D-606 (tracker), D-607 (U12 not merged, docker-ci commit proof), D-608 (R10 outcome, U-F fixed), D-609 (U19), D-610 (Z2 exceptions), D-611 (swarm route for `u7-*`).
- Real-torrent acceptance on the Phase 5 image passed (D-603, `ci-logs/real-torrent-20261116-091545.log`).

## 4. Exit checklist evidence

- **Z1.** Batches 1-3 all integrated (U1, U2, U5, U6, UA, UC in I1; UB, UD, UE, U3, U7, U6b, U16, UT in I2; U13, U14, U17, U18 in I3; U15, U19, UF in I4) with G1 rows, G2 `scripts/ci.sh`, G3 differential checks and G4 docker-ci (I1-I3; I4 has a ci.sh gate and its G3 is covered by VR-1/VR-3, see `docs/phase6/I4.md`). U12 deferred with reason (D-607). Per-integration G3 details: `docs/phase6/I1b.md`, `I2.md`, `I3.md`, `I3-swarm-env.md`.
- **Z2.** Done (b6a35f9, ef29fa0, D-610). Excl. shim 4274 → 3830 (SAFETY 4258 → 3820, MISSING 0); shim 96 → 96; incl. shim 4370 → 3926; R10 proxy 7459 → 7109. Named exceptions: `peer_io.rs` +1 production, `torrent_metainfo.rs` +1 production, and test code in `session_test.rs`, `blocklist_test.rs`, `p6_u16_regress.rs` (new), `p6_ue_regress.rs` (new). webseed.rs and file_posix.rs unchanged. Funnel modules "concentrated, not removed". Note: `docs/phase6/Z2-unsafe.md` header states "GROWTH FOUND, the rule is not met"; D-610 accepts it as an exception.
- **Z3.** Met with exceptions. UB-peer_io-001: fixed (U5), with `p6_utp_drained_tests`. `completion.rs` cross-thread Cells: fixed (U6 caches, U6b whole-state lock). FIX set: 17 fixed, 2 by decision (section 3b). Miri (`scripts/miri.sh`, 28 modules): no new UB; the 16 UB rows are at known sites M-02, N-01, F-08 (VR-2). Exceptions: cross-thread fields of `tr_torrent` written by the verify thread and the quark lookup-then-push race are still open (section 6). Tree Borrows not run.
- **Z4.** Met. D-605 (U11 study, `docs/phase6/U11-study.md`): `shim::Global` → std types GO (U15, done), `Result` pilot (U16, done), concurrency/API restructuring NO-GO, replacing kept C libraries NO-GO except the crc32c pilot (U16). libb64 and wildmat not done.
- **Z5.** VR on HEAD (`docs/phase6/VR.md`, `VR-parsers.md`):
  - `scripts/ci.sh`: PASS, 836 passed / 0 failed / 14 ignored, count-unsafe 3830 / SAFETY 3820 / MISSING 0 (`ci-logs/ci-p6-VR.log`). Devcheck 0 findings (1483 DEV rows, 164 withdrawn, 1319 active), `ci-logs/devcheck-p6-VR.log`.
  - `difftest-parsers`: benc 0/2531 differ, magnet 0/2492, json as in I3 (12/2590 vs stock reference, 8 with `-ffp-contract=off`), metainfo 49/2579 differ, all from the U-F fix (piece length outside range). 11 are C++ accepts / Rust rejects; 38 are reject on both sides with a different first error (`VR-parsers.md`).
  - `difftest-lib`: 31212 driver cases, 0 differ; remote 580 runs, 3 differ (`list-tie-order`, accepted U9c).
  - `difftest-peer`: 21455 inputs, 0 differ, 0 crash or hang.
  - `rpc-diff`: 2944 requests, 2925 identical, 19 expected (UB-rpc-400/401/402 and two known malformed cases). Unexpected: none.
  - `disk-compat all`: 18 runs rc 0, 0 failed view calls; 57 file pairs and 42 view values differ, the same counts as I1b and I3 (not reclassified in VR).
  - Swarm, 15/15 PASS: `rs-to-ref`, `ref-to-rs`, `tracker-smoke`, `tracker-smoke-utp`, `u8-verify`, `u8-speed-up`, `u8-speed-down`, `u8-blocklist`, `u8-move`, `u8-rename`, `u7-transport-mixed`, `u7-lpd-*` x2, `u7-dht-*` x2 (`u7-*` with `SWARM_ROUTE=1`, D-611). Logs `ci-logs/swarm-p4-*-p6-VR.log`.
  - `smoke-webui.sh`: PASS, 29 checks, 0 failures (`ci-logs/smoke-webui-p6-VR.log`).
  - Miri (`scripts/miri.sh`, Stacked Borrows, 28 modules, 274 tests): 98 clean, 16 UB (all at M-02 `announcer_udp.rs:1704`, N-01 `ip_cache.rs:827`, F-08 `web.rs:1210`), 37 timeout, 105 unsupported, 11 ffi, 7 ignored, 0 failed (`ci-logs/miri-p6-VR.log`).
  - ASan (`scripts/asan.sh smoke`): PASS, 0 sanitizer reports (`ci-logs/asan-p6-VR.log`).
  - Final `NO_CACHE=1 scripts/docker-ci.sh` (arm64 + amd64) from 153fc27: **DOCKER-CI PASS**: arm64 build 58 s, smoke PASS 134 s; amd64 (emulated) build 237 s, smoke PASS 136 s; commit label and source hash asserted; local multi-file download vs reference PASS on both (`docs/phase6/D-final.md`).

- **Z6.** Met. No module lost its `//@ upstream:` marker (Z2: 163 marker files in both trees). Refactored modules keep `// <original>` line comments. This file is `handover/phase-6.md`.

## 5. Final numbers

| Measure | Baseline (`port-1to1-baseline`) | Final (HEAD at VR) | Source |
|---|---|---|---|
| Tests passed / failed / ignored | 762 / 0 / 14 (57 binaries) | 836 / 0 / 14 | U0a 7a058b7; VR-1 `ci-p6-VR.log` |
| `unsafe` excl. shim (count-unsafe) | 4274 | 3830 | Z2 |
| SAFETY comments excl. shim | 4258 (MISSING 0) | 3820 (MISSING 0) | Z2 |
| `unsafe` incl. shim | 4370 | 3926 | Z2 |
| `shim/` unsafe | 96 | 96 | Z2 |
| Raw-pointer proxy excl. shim | 7459 | 7109 | Z2 |
| `scripts/ci.sh` | PASS | PASS (VR-1; I4 gate also PASS) | |
| docker-ci | Phase 5 final: PASS both arches | D1 PASS (batches 1-2, 094d580); DC NO_CACHE PASS at d6d2d45; final NO_CACHE PASS both arches at 153fc27 (D-final.md) | DC.md, D1.md |
| Real-torrent (user) | PASS on Phase 5 image (arm64) | PASS on the final Phase 6 image `rusty-transmission/transmission:latest` (tag 20261116-150806, `ci-logs/real-torrent-20261116-150806.log`): Sintel, 11 files, 129302391 bytes, both daemons 100 % (ref 157.3 s, Rust 100.4 s), haveValid=total, corruptEver=0, exit 0 after SIGTERM, 11 files SHA-256 identical | D-603, D-612 |

The amd64 image was built and tested under emulation on this arm64 host (as in Phase 5). VR runs were native arm64; amd64 tests ran only in docker-ci.

## 6. What was NOT done, and what is left

1. **U12 webseed** not merged (D-607). Branch `p6-u12` is deleted; commit 3c5b4ba still exists as an object but no branch refers to it, so `git gc` can remove it. Z2 reports webseed unchanged (92 → 92).
2. **Large upstream-churning modules** left on the 1:1 mapping except bug fixes: session, torrent, peer_mgr, rpcimpl, announcer*, web, webseed, peer_msgs, handshake, resume (deferred per the wip "refactor stable modules first"). Their unsafe counts are in section 3a.
3. **peer_mgr and rpcimpl statics** stay on `shim::UnsafeGlobal` (D-605, `docs/phase6/u15.md` "Remaining").
4. **Funnel modules** (D-608): unsafe keyword counts fell, raw-pointer use mostly did not. Listed in `Z2-unsafe.md` as "concentrated, not removed": announcer_http, bandwidth, file_piece_map, inout, session_thread, tr_getopt, tr_udp, variant_json, and as keyword-only changes: torrent_ctor, tr_strbuf, variant_benc, web_utils, create, peer_mse, quark, watchdir, dht_test, getopt_test.
5. **Miri gaps** (VR-2): Tree Borrows (`MIRI_TREE=1`) not run (needed for the TB-only sites in Phase 4); 37 timeouts (300 s per test); 105 unsupported (`fcntl`, FFI callbacks); 11 ffi; `dht_test` (12) and `handshake_test` (6) not runnable; `remove_test` not on the list and not run; `asan.sh test` not run. Known UB sites remain: M-02 (announcer_udp_test, 12 rows, `announcer_udp.rs:1704`), N-01 (ip_cache_test, `ip_cache.rs:827`), F-08 (web_test, libcurl pointer artefact).
6. **amd64** is emulated on this arm64 host (OrbStack); no native x86_64 run.
7. **UB-session-551 not fixed** (D-604, premise wrong); **UB-web_utils-001 premise wrong** (D-604, characterization test only).
8. **u11 stall tail** (I1b): the reproducer shows 9/57 runs over 100 s, all recovered (median 48 s, was 182 s). Noted, not a gate.
9. **Cross-thread state beyond `completion.rs`**: `tr_torrent` fields written by `on_piece_checked` on the verify thread (`checked_pieces_`, `verify_progress_`, dirty/changed flags) are still unsynchronised (`docs/phase6/u6b.md`, status open). `torrent.rs` is an upstream-churning module, so this waits for the large-module tranche.
10. **Quark race**: the lookup-then-push registration race in `quark.rs` remains, as upstream (`docs/phase6/u15.md`). UB-quark-001 (unchecked index) is a separate entry, not covered by U15.
11. **Swarm harness**: the I3 failures were `udp-route=0` (D-611). VR-3 ran with route 1, so the route-0 failure was not re-observed. `scripts/swarm.sh` line ~61 still misses `u7-*` (scripts are the upstream-watch track's).
12. **Documentation follow-ups done** (b8d7961): `Z3-ub-status.md` addendum (U-F fixed, UB-verify-001 closed by U19), DEVIATIONS `torrent_metainfo.013` extended with the 49 difftest-parsers differences (`VR-parsers.md`), UPSTREAM_BUGS "Fixed in Phase 6 (continued)" notes; devcheck 0 findings. The two U-F entries also appear in the earlier "found in P6" lines (append-only file, left as is).
13. **devcheck** is not part of `scripts/ci.sh` (the brief said it was; corrected in D-604). Integrators run it by hand.
14. **Leftover test litter**: 193 untracked directories `crates/libtransmission/transmission-test-*` (mtimes 16 Nov, 01:48 to 13:28 local, from test runs). Not gitignored, not deleted here.
15. **Working tree noise**: scripts rewrote tracked `ci-logs/*-p4*` and `ci-logs/rpc-diff-p4-results.json`, and many `ci-logs/*-p6-*` files are untracked. Commit only the intended paths.
16. **Real-torrent re-run** on the final Phase 6 image: done by the user, PASS (section 5, D-612).
17. **Multi-day soak on the Phase 6 image** is not done: the soak that ran (pre-Phase-6 binary) was stopped early at 6.34 h by the user (section 7, D-613); the multi-day soak is the user's own post-delivery step.

## 7. Closed: 72 h soak (`soaklong`), stopped early (D-613)

The soak (`docs/phase4/soak-long.md`, X6 in `handover/phase-4.md`) started 2026-11-16T11:53:15Z (planned end 2026-11-19T11:53:15Z) with the pre-Phase-6 binary (snapshot at HEAD d495939, before every Phase 6 commit, so it has neither U19 nor U-F nor U15; D-609). The user stopped it early on their own decision at 18:13:33Z, after 6.34 h (22816 s of workload), and ran `scripts/soak-long.sh stop`, `collect` and `clean`, all of which succeeded. Nothing is running or awaiting teardown.

- Exit codes (`ci-logs/soak-long/container-states.txt`): rs1 0, rs2 0, ref1 0, ref2 0, tracker 0, driver 0, all `oom=false`; samplers 143 (SIGTERM from `stop`). No Rust daemon crashed or exited non-zero, so the D-609 shutdown crash did not occur in this run.
- Workload: 963 downloads ok, 0 failed, 0 verify failures, 7593/7593 RPC ok, 0 crashes, 0 restarts, no panic/abort/RefCell line.
- Memory/fds: no leak (Rust RSS slope -0.2/-0.4 MiB/h, fds flat); CPU Rust/reference 0.88.
- One unexplained detail, not investigated: the Rust containers exited 14 s after the reference ones (18:13:47 vs 18:13:33) although all four logged `Closing transmission session... done.` at 18:13:31, exit 0.
- Evidence: `docs/phase4/soak-long-results.md`, `ci-logs/soak-long/` (committed in full, 16 MB). Verdict recorded in the X6 row and bullet of `handover/phase-4.md`.
- Not done: the multi-day soak. It is the user's own post-delivery step: from the repo root, rebuild `target/linux/release` from HEAD (the script snapshots it), then `scripts/soak-long.sh start` (`SOAK_TIMEOUT=<seconds>` sets the length, default 259200 = 72 h; details and `status`/`collect`/`clean` in `docs/phase4/soak-long.md`). Agents do not run it.

## 8. What a next phase needs

- The real-torrent command (top of this file) passed on the final image (D-612); the user re-runs it for every later image change.
- Carry the open items of section 6: `tr_torrent` cross-thread fields and the quark race (both upstream-visible, need design), `peer_mgr`/`rpcimpl` statics to std types, a real removal of raw-pointer use (U12 webseed, the funnel modules), the large-module tranche.
- Miri Tree Borrows pass, and the remaining Miri timeouts (longer budget or smaller tests).
- Native x86_64 CI runner for amd64 tests (not done in Phase 6; Phase 5 "what Phase 6 needs" item).
- Keep `scripts/docker-ci.sh` (both platforms, NO_CACHE) and the real-torrent command passing for every image change.
- Multi-day soak on the final image: the user's own post-delivery step (section 7, D-613); X6 stays "partly met" until then.
- Upstream-watch track: `scripts/swarm.sh` auto-route glob for `u7-*`; move devcheck into `scripts/ci.sh` if wanted.
