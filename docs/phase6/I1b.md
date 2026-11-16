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
