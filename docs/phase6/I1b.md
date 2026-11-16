# P6 I1b: integration of u2, u5, u6, ub, ud, ue (Part A)

Main tree, branch `port`. Unit u1 (77a679e) was cherry-picked as the second commit; its first commit 1cc006a was already on port as e5a3149 (I1a). u3 is not merged (not reviewed; worktree and branch `p6-u3` left alone).

## Cherry-picks (port commits, in order; no conflicts)

| Unit | Source commits | Port commits |
|---|---|---|
| u1 | 77a679e | 50ca1f0 |
| u2 | 06ad0ba, 402f789 | 0be402b, 6140c73 |
| u5 | 62f1311, c1ee533 | 7dcaa82, 997bb42 |
| u6 | 43a2d2a, ddeea14, a989140 | be8e372, 2aca940, ff37c68 |
| ub | b83f944, 4d4ae8c | 4a6ca93, bf35f14 |
| ud | 526ddde, c88255b | 95605db, 9912161 |
| ue | 478b0ef, 3075c39 | 2a89d5d, dcb200e |

Conflicts: none. The expected `tests/mod.rs` and `session.rs` conflicts did not occur (session.rs was already merged by I1a).

## Rows

- DEVIATIONS.md (appended; the header already lists `p6-fix` and `p6-refactor`, so D-604 needed no change): `completion.001` and `completion.002` updated in place to the Mutex-backed cache (line numbers moved); new `completion.004`, `peer_io.121`, `verify.007`, `file_piece_map.002`, `torrent_files.007` (category `p6-refactor`, as u2 describes a refactor), `edit.270`-`edit.272`, `utils.020`, `session_alt_speeds.005`, `rpcimpl.502`, `variant_json.011`, `makemeta.300`, `makemeta.301`. No id collisions. u1's CORRECTION rows (log.002, log.009) were already on port from I1a.
- LEDGER.csv: P6 notes appended to the source rows of `file-piece-map.cc` (u2), `torrent-files.cc` (u2), `verify.cc` (u2), `peer-io.cc` (u5).
- UPSTREAM_BUGS.md: append-only entries added to the existing "Fixed in Phase 6" section for UB-peer_io-001, UB-edit-300, UB-edit-301, UB-utils-004, UB-rpc-400, UB-rpc-401, UB-rpc-402, UB-makemeta-001, UB-makemeta-002, and the UB-web_utils-001 correction. The status lines of the existing entries are not edited. UB-verify-001 stays open (u2).
- DECISIONS.md: not edited.

## Logs

Staged: `ci-logs/ci-p6-u2.log`, `ci-p6-u5.log`, `ci-p6-u6.log`, `ci-p6-ub.log`, `ci-p6-ud.log`, `ci-p6-ud-r2.log`, `ci-p6-ue.log`, `ci-p6-ue-r2.log`, and the gate log `ci-p6-I1b.log`. Not staged: `ci-logs/ci-p6-u1.log`, which was already modified in the main tree before this integration and belongs to another agent.

## Gate (on the merged tree, `scripts/ci.sh`, perl alarm 5400 s)

- CI PASSED (rc 0), 59 test binaries.
- Tests: **787 passed / 0 failed / 14 ignored** (baseline >= 768 / 0 / <= 14).
- count-unsafe: **TOTAL unsafe=4149, SAFETY=4137, MISSING 0** (no MISSING lines printed). I1a was 4202 / 4189 / 0.

Note: other agents committed analysis docs and handover files on `port` while the gate ran (a758ab2 and earlier: DECISIONS.md, docs/phase6/R3-review.md, U11-study.md, tracker-announce.md, handover/phase-6-wip.md). None of them changes source files, so the gate covers the merged code.

## Worktrees and branches

Each unit's commits were verified on port (`git cherry port p6-<u>` shows no `+` lines), and the worktrees had no tracked changes. Removed as step 7: worktrees `target/wt/p6-{u1,u2,u5,u6,ub,ud,ue}` and branches `p6-{u1,u2,u5,u6,ub,ud,ue}`.

## Not done here

Part B (G3 differential checks) was not requested for this worker. Nothing pushed.

## Part B slice 1 (G3: difftest suites, rpc-diff, disk-compat)

Tree: `port` at 1f10559 (the crates, tools and scripts are unchanged since it; the Rust sources are older than `target/linux/release/transmission-daemon`, so no `BUILD=1`). Each script ran alone, in order, under `perl -e 'alarm shift; exec @ARGV ...'`. The scripts also rewrite their tracked Phase 4 logs in `ci-logs/` (see the last paragraph); the full output of each run is in the `-p6-I1b` log named below. Nothing pushed, `scripts/` not edited, no background shells, no Docker prune, `soaklong` and `soak-*` untouched. Slice 2 (swarm, miri, asan, smoke, u11) ran concurrently; its logs are not part of this commit.

| Script | Alarm (s) | rc | Result | Log |
|---|---|---|---|---|
| `difftest-parsers.sh` | 1800 | 0 | PASS. Summary table identical to the committed Phase 4 run. Stock reference vs Rust release: benc 0/2531, metainfo 0/2579, magnet 0/2492 differ; json 12/2590 differ (8 reference crashes, 3 classes), the same as Phase 4. Reference rebuilt -ffp-contract=off: json 8/2590 (one class). Rust debug vs release: json 15, metainfo 27, as before. No new difference. | `ci-logs/difftest-parsers-p6-I1b.log` |
| `difftest-lib.sh` | 3600 | 0 | PASS for the libraries: 31212 driver-mode cases in 14 modes, 0 differ, 0 unclassified. Whole-program: transmission-show 442, -create 20, -edit 21, all agree. transmission-remote vs canned server: 580 runs, 577 agree, 3 differ, all class A-low `list-tie-order` (U9a A3, accepted in Phase 4 U9c). remote.361 and session.455 agree. | `ci-logs/difftest-lib-p6-I1b.log` |
| `difftest-peer.sh` | 3600 | 0 | PASS. 21455 inputs over 8 modes (compact, bitfield, clientid, mse, announce, scrape, msgs, handshake): 0 differ, 0 crash. | `ci-logs/difftest-peer-p6-I1b.log` |
| `rpc-diff.sh` | 900 per batch, then report | 0 | 2944 requests, 2925 identical, 19 differ. Run as 4 batches (under 10 min each, as U3 requires) plus `report`. Every difference is explained below; none is unexpected. | `ci-logs/rpc-diff-p6-I1b.log` (stdout), `ci-logs/rpc-diff-report-p6-I1b.log` (full report) |
| `disk-compat.sh all` | 1800 | 0 | Scenario rc 0 in every stage, views 0 failed, stats checks OK. 57 file pairs and 42 view values differ; all are explained below. | `ci-logs/disk-compat-p6-I1b.log` (stdout), `ci-logs/disk-compat-report-p6-I1b.log` (full report) |

### rpc-diff: the 19 differing requests

- Expected (UB-rpc-401, ub.md): `protocol.0086.batch-empty` and `protocol.0092.batch-empty-again` (`[]`). Reference: no answer (timeout). Rust: HTTP 200 with the -32600 error. 2 requests.
- Expected (UB-rpc-400, ub.md): groups `hang-alt_speed_time_end-1` and `-60`. Reference hangs on the `session_set` of `alt_speed_time_end` (-1 or -60); that request and the two after it (`session_get-after`, `session_stats-after`) are unanswered on the reference and answered by Rust. 3 requests per group, 6 in total.
- Expected (UB-rpc-402, ub.md): `torrent_get` of `seed_ratio_limit` after 1e57, 1e100 or 1e308. Reference prints `"seed_ratio_limit":,` (invalid JSON), Rust prints `null`. Groups `d163-torrent-*-stop` 2 each and `d163-torrent-*-close` 1 each. 9 requests.
- Not expected by ub.md, but already known from Phase 4 and not new: `malformed.0029.number-huge-int` and `malformed.0042.number-123456789.123456789`. The request id is echoed as a double; reference `1.2345678901234568e29`, Rust `1.2345678901234566e29` (for 0029). Documented in `docs/phase4/U3-rpc.md` §6.1; the committed Phase 4 report (ac4b4aa) has the same 2 differences. 2 requests.
- Prediction that did not hold: ub.md also predicted differences in the `d163-session-*` groups. Observed: 0 differences in all six groups, and the reference and Rust agree there. Not a new difference, but ub.md section 3 is wrong about those groups; the integrator should correct the list if it is kept.
- Daemon exit and crash lines in the report: all groups end as expected (`stopped-by-harness:137` where the group is "running"); no OOM.

### disk-compat: explained differences

- Expected (ua.md, the bandwidth-group fix): `bandwidth-groups.json` `speed_limit` values after a restart. Reference keeps `0` (D1, bug in the reference); Rust keeps 5 / 77 / 88 kB/s. This is the only ref-vs-Rust view difference (`B views: same input`, 3 values per comparison, and the round trips). The `A-ref before stop vs ref after load` rows (reference loses its limits) are the same reference bug, unchanged.
- Known, unchanged from Phase 4 U4 (D2, shared by both implementations, not ref vs Rust): resume `progress.pieces` (`all` -> `none`), `progress.mtimes`, `incomplete-dir` after the first restart.
- Known (D3): `session-count` +1 per start and `seconds-active`, normalised as before.
- Known (D5): `cold1` views, `blocklist_size` 0 when only `settings.json` is given. The `session_get` `id` value (82 vs 1) in the same cold1 view rows is also identical to the committed Phase 4 report (`ci-logs/disk-compat-p4-final.log`).
- Known (random port): `cold2` views, `peer_port` (56652 vs 59449), settings `peer-port-random-on-start`.
- No difference in `settings.json`, `stats.json` (beyond D3), `queue.json`, `torrents/`, or resume files between the two implementations on the same input, apart from the bandwidth-group limits above. Compared with the committed Phase 4 final log (`ci-logs/disk-compat-p4-final.log`), the only changed rows are the D1 ones (ref vs Rust, and the round trips).

### Unexpected differences

None found in the 5 scripts. (The only items to look at are the ub.md section 3 prediction for `d163-session-*`, which did not happen, and the D1 flip, which is the intended ua fix.)

### Tracked files rewritten by the scripts (not committed)

The scripts overwrote tracked Phase 4 reports: `ci-logs/difftest-parsers-p4.log`, `ci-logs/difftest-lib-p4.log`, `ci-logs/difftest-peer-p4.log`, `ci-logs/rpc-diff-p4.log`, `ci-logs/rpc-diff-p4-results.json`, `ci-logs/disk-compat-p4.log`, `ci-logs/disk-compat-p4-results.json`. They stay modified in the working tree and are not part of this commit; `git checkout --` restores them. The P6 results are in the new `-p6-I1b` logs above.

## Part B slice 2 (G3: swarm, u11, miri, asan, smoke)

Tree: `port` at 7ce03c4 for the record. No file under `crates/` or `scripts/` differs between 28d910c (the commit the u11 daemon was built from, per `target/u11/u11p6i1b/out/info.txt`) and HEAD, so the binary and sources match. The u11 release daemon has 9 `p6-fix: UB-peer_io-001` markers in `peer_io.rs` (u5). Each script ran alone, in order, under `perl -e 'alarm shift; exec @ARGV ...'`. No script hit its alarm; no `soaklong` project, `soak-*` image or `target/soak-long` was touched; no Docker prune.

### Swarm (previous worker, logs `ci-logs/swarm-*-p6-I1b.log`, `swarm-p4-*-p6-I1b.log`)

10 of 10 PASS, `RESULT ... status=PASS` with all rounds passed: u8-speed-up 3/3, u8-speed-down 3/3, tracker-smoke-utp 2/2, u8-verify 3/3, u8-blocklist 3/3, u8-move 3/3, u8-rename 3/3, rs-to-ref 5/5, ref-to-rs 5/5, tracker-smoke 2/2.

### u11 (stall reproducer, project `u11p6i1b`)

- Run: `U11_SECONDS=900 U11_CHAOS=altfix`, uTP on (default), 4 Rust leechers (rsl1..rsl4), Rust seeder rs1, C++ reference seeder ref1, tracker, driver. Started 10:29 local (13:29Z), driver exited 0 at 13:46Z.
- Driver result line: `U11-END {"runs": 57, "ok": 57, "stalls": 7, "stall_recovered": 7, "stall_unrecovered": 0, "failed": 0}`.
- Run durations from the 57 `RUN-OK` lines: median 47.8 s, mean 67.1 s, max 189.6 s; 9 of 57 over 100 s; 8 of 57 with a max gap of 25 s or more. The 7 stall flags (no progress for 25 s) recovered after 1 to 49 s.
- Comparison with `docs/phase4/U11-stall.md` section 6 (limit on, uTP on, same chaos): unfixed Rust x1 had median 182 s, 21 of 35 rounds over 100 s, 18 of 35 with a gap of 25 s or more. The experimental `utp_read_drained` call (x5) had median 45 s and 7 of 80 over 100 s. This run: median matches the fixed figure. The tail (9 of 57 over 100 s, 8 of 57 with a gap of 25 s or more) is far below the unfixed figures but not zero, and is higher in share than x5. The sample is small, the host load and chaos timing differ, and this run has no C++ control, so it does not settle the tail. Verdict: the u5 fix removes the bulk of the stall (median 182 s to 48 s). The "Rust no longer stalls" expectation is only partly met: 8 runs still show a 25 s gap, all recovered. The section 6 residual (request timeout and 2000-deep request queue under a limit) is the likely cause; not investigated here.
- Down: `scripts/u11.sh down u11p6i1b` collected logs to `ci-logs/u11-p4-u11p6i1b-{driver.log,counters.json,info.txt,containers.log}` (the script's own `p4` file naming). All 8 containers removed (`docker ps -a` count for the project: 0). The 13 stall JSON and leech/ref/rs log sets stayed in `target/u11/u11p6i1b/out/` (not committed).

### Miri (`scripts/miri.sh <module>`, default SB, Phase 4 list)

The requested names that are test modules in `docs/phase4/miri-list.md` are six: `completion_test`, `session_alt_speeds_test`, `torrent_files_test`, `makemeta_test`, `resume_test`, `session_test`. The other requested names (verify, file_piece_map, peer_io, rpcimpl, variant_json, edit, utils, web_utils, log, tr_getopt, blocklist, inout, file_posix) are not test modules in that list, so they were not run. Results (67 new rows, `target/linux-nightly/miri-results.tsv` rows 692 to 758; per-test comparison in `ci-logs/miri-p6-I1b.log`):

| Module | Phase 6 new rows | Phase 4 comparison |
|---|---|---|
| completion_test | 15 clean, 1 timeout (`sizeWhenDone`) | 4 tests were UB in Phase 4 (leftUntilDone, percentCompleteAndDone, wantNone, sizeWhenDone); 3 now clean, sizeWhenDone now timeout |
| session_alt_speeds_test | 2 clean, 1 ffi (`localtime`, canSchedule) | same as Phase 4 |
| torrent_files_test | 8 clean | `mimeType` was ffi (`localtime`) in Phase 4, now clean |
| makemeta_test | 13 clean | 11 tests were UB in Phase 4 (SharedReadOnly retag), now clean |
| resume_test | 14 unsupported (`fcntl` 0x25) | same as Phase 4; 1 new test (`p6TimeCheckedEmptyListLoads`), same class |
| session_test | 13 unsupported (`fcntl` 0x25) | same as Phase 4; 1 new test (`p6BandwidthGroupLimitsSurviveRestart`), same class |

New UB: none. Differences against Phase 4 (for the integrator to look at, not fixed here): 14 Phase 4 UB tests became clean and one became a 300 s timeout. The Phase 4 UB rows in the tsv are not superseded by any later row of the same test, while `docs/phase4/miri-list.md` M-06 says U2b cleaned `makemeta_test` after the F-01 fix. So the source of the change (a fix in the tree, or the native shim build) is not established. Do not treat the Miri clean results as a verified UB fix until that is traced.

### ASan smoke (`scripts/asan.sh smoke`)

PASS. 29 checks PASS, 0 FAIL, `ASan/LSan reports from the smoke run: 0`, `=== asan smoke PASS`, `SUMMARY: 0 failure(s)`. Log `ci-logs/asan-smoke-p6-I1b.log`. The script also appended to `ci-logs/asan-p4.log` (not committed).

### Web UI smoke (`scripts/smoke-webui.sh`)

PASS. 29 checks PASS, 0 FAIL, `SUMMARY: 0 failure(s)`. Log `ci-logs/smoke-webui-p6-I1b.log`.

### Unexpected differences

- u11: the stall flags (8 runs with a gap of 25 s or more) are not zero, though all recovered. Expected per section 6, but not the "no stall" outcome.
- Miri: 14 Phase 4 UB rows now clean, 1 now timeout; source not traced (see above).
- Nothing new in ASan or the web UI smoke.
