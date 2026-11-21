# COORD 88 handover (track A, cell A88, D-9400..D-9499), 2026-11-21

## State
- Cell A88 (RW-19 + UNS-07 rest) is GATED and GREEN and NOT LANDED. The OWNER accepted the gate. COORD 92 lands it, then starts RW-19b.
- Branch `A88-RW19`, worktree target/wt/A88-RW19 (build directory deleted). Gated code commit **0a65912d**. Records head: this handover commit, on top of 83063808.
- Stacked gate (D-19044): A88 was rebased onto C87g **8f34bfb3** (C87 with its daemon fix, based on `port` 18dc8d67) and gated there. Gate runs on bec3d33d. 0a65912d adds only one comment line in tests/uns07r_regress.rs; the OWNER ruled the bec3d33d runs valid for it, and the unsafe count, fmt, devcheck and cargo deny were re-run on 0a65912d.
- B86 (track B) is stacked on A88 (bec3d33d / 0a65912d). It holds peer_mgr.rs, rpcimpl.rs, blocklist.rs, tr_dht.rs and tests/dht_test.rs from that commit.
- D-ids used: 9401, 9430, 9440, 9450, 9460, 9461, 9470, 9471, 9490, 9491. Next free: D-9402.

## Landing steps (COORD 92)
1. Wait until C87 is on `port`: `git merge-base --is-ancestor 8f34bfb3 port`.
2. Landing check: `git diff --stat 8f34bfb3 port -- crates scripts tools vendor Cargo.toml Cargo.lock` must be EMPTY. If C87's code changed after 8f34bfb3, the OWNER says so. Then rebase onto `port` and re-run G0, full `scripts/asan.sh test`, GRPC and GS on the new head, with fmt, devcheck and count-unsafe first (rc 0). Re-run more if C87's change touches their inputs.
3. Records-only rebase: in target/wt/A88-RW19 run `git rebase --onto port 8f34bfb3 A88-RW19` (D-86 gotcha: `--onto`, else git replays C87's commits). On a DECISIONS/DEVIATIONS/LEDGER/PLAN append conflict keep both sides, then check for duplicate D-/DEV ids. Then confirm that `git diff <C87 commit on port> A88-RW19 -- crates scripts tools vendor Cargo.toml Cargo.lock` equals `git diff 8f34bfb3 0a65912d -- <same paths>`.
4. Under target/port.lock (`mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`; release with `rmdir` of it on its own):
   - `git log port..A88-RW19 -i --grep='co-authored-by' --format=%h` must print nothing;
   - `grep -n '^<<<<<<<\|^>>>>>>>\|^=======$' DECISIONS.md DEVIATIONS.md` must print nothing, with no stray `>` lines;
   - no duplicate D-number;
   - `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0;
   - then fast-forward `port`.
5. **Blocker for the fast-forward in the main checkout**: gate part 2 (GPe/GRPC/GS/GK scripts) wrote 67 untracked copies of its logs into the MAIN checkout's ci-logs/: A88g-gs-*, A88g2-load.txt, build-A88g2-release.log, gk-A88g.*, gpe-A88g.*, grpc-A88g*, gs-A88g-summary.log and swarm-A88g-<scenario>.log x52. The gates themselves ran on target/wt/A88-gate2 (grpc git_head bec3d33d). Several of these paths are tracked on A88-RW19 with the same content, so `git merge --ff-only` will refuse to overwrite them. RULEBOOK says ci-logs are never deleted: ask the OWNER before removing the duplicates; `cmp` each against `git show A88-RW19:<path>` first.

## Done (notes in docs/audit/batches/A88/)
- **RW-19 done, staged S0-S7** (D-9401). Design r1/r2 FIX, r3 ACCEPT. Each stage reviewed ACCEPT (RW-19-code-review-S01/S2/S3/S4/S5/S67.md). Notes: RW-19-code-note.md, S0-mutations.md, interim-checks.md.
  - Goldens rw19_* 12, in tests/rw18_regress.rs; base mutations 12/12 killed; site mutations M1c/M1e/M1f/M5c/M1g killed. Miri rw19_miri: UB on the base, rc 0 after S3.
  - Production unsafe: -4 booked (D-685), -6 measured.
- **UNS-07 rest partial** (D-9470, D-9471): torrent.rs 18 session derefs via `session_ref()` (booked as moved into the funnel, 0); rpcimpl.rs:1248 Box::from_raw -> ManuallyDrop (-1 real); goldens tests/uns07r_regress.rs. Plan, review and code review: UNS-07-plan.md, UNS-07-plan-review.md, UNS-07-code-review.md.
- **Gate (D-9490, gate-A88g.md):**
  - G0 1889/0/12 = ci-B92 1864 + 25 (12 rw19, 4 uns07r, 9 C87 rw31e); 0 real missing names. The ci-C87g.log base (1725) lacks B92's shim libtests.
  - Unsafe 1834: production 1218 vs C87g 1240 (-22), tests 616 vs 569. shim/ holds 98 more unsafe sites (81 production, 17 tests), given beside the count (D-19044).
  - Full ASan rc 0, 185 groups (+uns07r).
  - GPe identical to A86s; GRPC 2944/2690/254/29 identical; GS 52/52; GK equal to C77r2 (clock deltas only); 90 hang loops 0 hangs, 0 failures.
- OWNER rulings received: D-19038 (RW-19b, RW-31f adds, RW-27 status), D-19043 (UNS-07b, RW-19b adds, HK-29, "Builds" rule), D-19044 (gate chain).

## Next cell: RW-19b and UNS-07b
- **RW-19b**: docs/audit/PLAN-units-rewrites.md "### RW-19b".
  - Its Design text: the R2 Add of design sec. 8, plus item 30, plus the open RW-27 adds (A85 rest and A86 `add_pex(&mut self)`, D-19038), plus the D-19043 add (owning `Box<tr_torrent>`, queue get_pos/set_pos).
  - Order inside it: item 32 first (alt-speed `&mut self` set; cost the "return the decision" option first), then 15, 16, 18, 24, 26, 27, 28, 30 and the item-4 setters. Each item needs a per-path trace and an unsafe budget before code.
  - Also LOW rests: peer_io.rs:945 stale SAFETY comment; peer_mgr.rs:1566 NonNull<dyn TimerMaker> (read only).
- **LEFT items of RW-19** (20; design sec. 5, homes per D-19038):
  - 2, 7, 10, 13, 14, 20: closed as accepted.
  - 1, 3, 12: RW-31f.
  - 15, 16, 18, 24, 26, 27, 28, 30, 32 and the item-4 raw fns (daemon-called, lock-before-reference, raw-by-design, re-entrant setters): RW-19b.
  - 25: RW-27, which has no cell left (D-19038), so it now goes with RW-19b's RW-27 adds.
  - 35 (initImpl `&mut` across the blocklist load emit, pre-existing): RW-19b.
- **UNS-07b**: docs/audit/PLAN-units-unsafe.md "### UNS-07b". Typed rename callback for `tr_torrentRenamePath` (torrent.rs, rpcimpl.rs, tests); runs in the RW-19b cell. Still LEFT from UNS-07 without a unit: VerifyMediator ctor type.

## Gotchas
- Mutation runs and anything that may crash run in the Linux container (the host has no cmake anyway). L2: no assert or unwrap on the session thread or in extern "C" callbacks, because a panic there aborts the process.
- `//|` lines never move (line-check).
- The ASan allow list keys rows by line (docs/audit/asan-allow.txt): moving ip_cache.rs:498 broke the group once.
- count-unsafe wants `// SAFETY:` directly above each `unsafe`. Run it with fmt and devcheck before every gate.
- swarm.sh, rpc-diff.sh and the other part-2 scripts write logs into the MAIN checkout's ci-logs even when run from a gate worktree; tell runners to collect the logs from there.
- `nohup ... &` is denied. Runners poll when the harness backgrounds a long call.

## Findings / slips (D-9491)
- G0 rc 1 on bec3d33d from the count-unsafe step only (SAFETY line), found by B86, fixed by 0a65912d.
- Interim check 3 first G0 try died on a missing rcgu.o: HK-29 closed "not shown" (D-19044), so it stays an unexplained finding.
- Light unsafe-count run started at load 21.03 and the release build at 20.99 without waiting.
- Denied (runner 88-G1, not retried): `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A88-gate && uptime > ci-logs/ci-A88i1.load && nohup sh -c 'COMPOSE_PROJECT_NAME=swa scripts/ci.sh; echo $? > ci-logs/ci-A88i1.log.rc' > ci-logs/ci-A88i1.log 2>&1 &`

## Clean-up
- Done: worktrees A88-gate, A88-gate2, A88-rev, A88-P and A88-fix removed. Branches deleted: A88-fix 0a65912d (fast-forwarded into A88-RW19), A88-P c70f7556 and A88-rev 6b358817 (cherry-picked onto A88-RW19). Build dir target/wt/A88-RW19/target deleted. No heavyA2, heavyA3, gpe2, gk or port lock held. Docker project swa: nothing left. Networks diskcompat-net (created 2026-11-15) and swc_swarm are not this cell's and were left alone.
- Owed after landing (COORD 92):
  - `git worktree remove /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A88-RW19` (`--force` only if status shows nothing but logs/upstream);
  - `git branch -D A88-RW19` once its commits are on `port`;
  - the untracked duplicate logs in the main checkout ci-logs (step 5);
  - clear target/sched/inflight-A.txt.
- Free disk: 100 GiB at the start, 92 GiB at the end (B86 and C87 build dirs are not this cell's).
