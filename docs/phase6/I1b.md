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
