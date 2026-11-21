# COORD 92 handover (track A, cell A92 = RW-19b wave 1 + UNS-07b, D-9800..D-9899), 2026-11-21

## State
- Two cells GATED, NOT LANDED; the chain waits on C87's re-gate (D-19046, D-19047). COORD 95 lands both and runs wave 2.
  - **A88**: branch `A88-RW19` (records head 4677f13a, gated code 0a65912d), worktree target/wt/A88-RW19 (no build dir). Handover: handover/coord-88.md on that branch.
  - **A92**: branch `A92-RW` (records head = this handover commit; gated head **fb30d66d**), worktree target/wt/A92-RW (build dir deleted). Stacked on B89 2c048030 (gated code fdbfd68d). Gate record docs/audit/batches/A92/GATE.md (D-9806, D-9807).
- Chain to land, in order: C87 (C87g 8be43501) -> A88 -> B86 (COORD 94) -> B89 (COORD 94) -> A92.
- fb30d66d = A92 work 23a56597 + leak fix 7d4a9be5 + **gate-only commit fb30d66d** (cherry-pick of C87g 8be43501's crates/daemon/tests/rw31e_daemon.rs, D-19047 point 4). That commit becomes empty and drops out when A92-RW is rebased onto a `port` that already has C87g.
- D-ids used: 9801-9807. Next free: D-9808.

## Landing A88 (when the OWNER says C87 is on `port`)
1. `git merge-base --is-ancestor 8be43501 port` (C87g landed). Check per D-19047: `git diff --stat 0a65912d port -- crates scripts tools vendor Cargo.toml Cargo.lock` lists ONLY crates/daemon/tests/rw31e_daemon.rs (C87's test-only change). Anything else: tell the OWNER; A88 then rebases and re-runs G0, full ASan, GRPC, GS (fmt, devcheck, count-unsafe first).
2. Records-only rebase in target/wt/A88-RW19: `git rebase --onto port 8f34bfb3 A88-RW19` (`--onto`, else C87's commits replay). Append conflicts in DECISIONS/DEVIATIONS/LEDGER/PLAN: keep both, then check duplicate D-/DEV ids. Then `git diff port A88-RW19 -- crates scripts tools vendor Cargo.toml Cargo.lock` must equal `git diff 8f34bfb3 0a65912d -- <same paths>`.
3. Blocker for the fast-forward: 67 untracked A88 gate logs in the MAIN checkout's ci-logs/ (A88g-gs-*, A88g2-load.txt, build-A88g2-release.log, gk-A88g.*, gpe-A88g.*, grpc-A88g*, gs-A88g-summary.log, swarm-A88g-<scenario>.log x52). List: `git ls-files --others --exclude-standard ci-logs | grep A88g` (67 lines; 10 of them collide with paths tracked on A88-RW19). MOVE, never delete: `mkdir /Users/amartins/Desktop/1um/rusty-transmission/ci-logs/A88-pre-integration-untracked`, then one `mv <full path> <full path>` per file (no globs, no loop). Report the count.
4. Under `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock` (release `rmdir` of it, on its own): `git log port..A88-RW19 -i --grep='co-authored-by' --format=%h` empty; `grep -n '^<<<<<<<\|^>>>>>>>\|^=======$' DECISIONS.md DEVIATIONS.md` empty and no stray `>` lines; `grep -o '^- D-[0-9]*' DECISIONS.md | sort | uniq -d` empty; `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0; then in the main checkout `git merge --ff-only A88-RW19`.
5. After landing: `git worktree remove /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A88-RW19` (`--force` only if status shows nothing but logs/upstream); `git branch -D A88-RW19`; tell the OWNER the landed commit. B86 lands next (COORD 94).

## Landing A92 (after C87, A88, B86 and B89 are on `port`)
1. In target/wt/A92-RW: `git rebase --onto port 2c048030 A92-RW` (2c048030 = B89 records head A92 sits on; if B89 landed with other records commits that is still fine: only A92's commits replay). The gate-only commit fb30d66d must drop out as empty (C87g's file already on `port`); `git rebase --skip` it if git stops on it as empty. Conflicts seen so far: tests/mod.rs (one line each side, keep both), DEVIATIONS.md appends (keep both).
2. Code check: `git diff --stat fb30d66d A92-RW -- crates scripts tools vendor Cargo.toml Cargo.lock` must be EMPTY (D-19045/OWNER: land with no re-run). If C87's test file changed again: re-run G0 only (OWNER). If any earlier cell's code changed otherwise: D-642 (rebase, G0, plus the differential gates whose inputs changed; full ASan per D-690).
3. Under port.lock: the same checks as A88 step 4 on A92-RW, then `git merge --ff-only A92-RW`.
4. After landing: `git worktree remove /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A92-RW` (`--force` only if status shows nothing but logs/upstream); `git branch -D A92-RW`; clear the A92 line of target/sched/inflight-A.txt.
5. Track B's RW-31c and track C re-stacked on fb30d66d and land after A92.

## Done (notes in docs/audit/batches/A92/)
- **UNS-07b** done (D-9801): typed `+ Send` rename closure, no `void*`; production net 0 (AssertSend moved into the rpcimpl.rs caller); DEV torrent.595. Follow-on `tr_rpc_response_func: Send` written as an RW-31d Add.
- **RW-19b partial, wave 1** (D-9802): design r3 (RW-19b-design.md) after reviews r1 (22 findings) and r2 (12). Stages S0 goldens, S1 item 32 (decision returned, `&self` mediator), S2 26b/26e/26f (cache/inout own-path flush, tr_ioWrite split), S3a item 35, S3b item 35b, S4 Q/Qs/C6s/L1/L2/A3/26a/25; each with a separate opus review (notes RW-19b-S*-note.md, reviews RW-19b-code-review-S*.md). Mutations 8 (S0) + 4 (S1) + 1+1 (S2) + 3 (S3b) killed; init-load test added (S3a review). Miri rw19b 4 tests UB on base, clean after.
- Unsafe: production 1187 (B89) -> 1184 measured, -1 booked (S4 real removal; S2's -2 are moves, D-685, D-9804).
- Gate (D-9806): G0 1939/0/12 (+16), unsafe 1803 = 1184 + 619, full ASan rc 0 192 groups, GS 52/52, GPe and GRPC identical, hang loops 120/0, Miri 4/4.
- OWNER rulings: D-647 pattern with B89 (session.rs, rpcimpl.rs), D-19045 (R1-R5), BUG-88, gate base B89.

## Next: RW-19b wave 2 (design r3 sec. 3-7; D-19045)
- R1 rule: each stage takes the sound form with the lowest count that keeps the order of effects; a stage with net production raise above +6 goes to the OWNER with the by-id/handle alternative costed BEFORE code.
- **S5** item 30 (`init` hands the Box root to addTorrent; BUG-86 free under protector): +4 booked; torrent.rs; G30/M30a; filters `resume torrents`. Allowed by D-19045. Item 16 closes when S5 lands.
- **S6** items 15/15b (set_metainfo completion chain may free the torrent): +3..+6; torrent_magnet.rs, torrent.rs, tests/bug86_regress.rs(:355); G15/M15. Allowed if it stays <= +6; else OWNER first.
- **S7** items 24 + Start/StartNow, 36 (`tr_torrentRemove(&mut)` frees under protector), F18 (freeTorrent Box parameter: observers reach the torrent through the table pointer during the `doomed_` emit; review r2 N12 has the corrected reason), 16-C3: **by-id form** (about -8 vs +17..+26) unless its design shows a behaviour change; touches torrent.rs, inout.rs, peer_mgr.rs, peer_msgs.rs, rpcimpl.rs, announcer.rs, session.rs, tools/difftest session_modes.rs, ~28 test files: needs its own stage design + review first; G36/M36, A88 G4-G6.
- **S8** items 27, 28, 26d, CL, read-path flush error, S2 own-path error frames (torrent.rs:4479/:4512 at f3c2ce21 gain a protector at the error step; same event is UB on base): 0..+2; cache.rs, inout.rs, session.rs, peer_msgs.rs, webseed.rs, torrent.rs; G27a-b/M27a-b. **BUG-88** (PLAN-units-bugs.md; dropped write when an existing path cannot be opened; same upstream) runs with it: first re-read upstream, the caller should get the torrent's local error.
- **S9** webseed peer handle (closes UNS-06b item (d), D-19045 R3): 0..+2; webseed.rs, peer_mgr.rs, tests/rw10_webseed_golden.rs, tests/bug72_regress.rs.
- Not done (D-19045 R2): `tr_torrents` owning `Box<tr_torrent>` (recorded with reason).
- Open notes: S4 review N1 torrent.rs:~7079 stale comment (fix in S7); S0 review F3: 1 rw19b_miri row was failing until S3b (fixed now; rw18_regress not in miri.sh default modules); UNS-07 rest VerifyMediator ctor type has no unit.
- Shared lines with track B (D-647, OWNER): RW-31c (B) changes peer_io.rs 893, 895, 956, 957, ~1140-1160, ~1690-1785 and session.rs ~4525-4590 (BoundSocket); A holds peer_io.rs 943-947 and the session.rs ranges in RW-19b-design.md sec. 6. B89 (UNS-06b) did not touch session.rs; whoever integrates second rebases. Ask the OWNER before editing B's lines.

## Gotchas
- Cargo on the host goes through `scripts/dev.sh` (no cmake on host); commands in RW-19b-S0-note.md. Mutations and anything that may crash run in the Linux container.
- Part-2 gate scripts may write into the MAIN checkout ci-logs; runners must move their files out (that is what left A88's 67 files).
- Two gate worktrees in parallel work (one build per target dir); both use compose project `swa`: a runner must not `docker compose -p swa down` while the other runs.
- Workers still slip into background waits (`docker wait ... &`; harness moving long foreground waits); say it in bold in every task.
- The account usage limit cut worker 92-C4 mid-S3b; a fresh worker checked its uncommitted hunks and kept them.
- A tidy-up `rm -rf` of a build dir by a haiku worker was denied by the auto-mode classifier; the COORD removed /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A92-RW/target itself on the OWNER's clean-up order.

## Clean-up done
- Worktrees removed: A92-U7, A92-rev, A92-gate, A92-gate2. Branches deleted: A92-U7 cf50e613, A92-gate eccb0c0f, A92-gate2 99b70217 (their commits are on A92-RW, rebased/cherry-picked). Build dir target/wt/A92-RW/target deleted. heavyA2/heavyA3 released. No swa containers left. Kept: branches A88-RW19, A92-RW and their worktrees.
- Free disk: 92 GiB at the start, 59 GiB before the clean-up (another track's builds included), see the final report for after.
