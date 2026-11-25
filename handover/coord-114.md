# COORD 114 handover (track A, cell A106), 2026-11-24

Cell A106 LANDED: port f3feca06b -> d40f04157 (fast-forward; rebased with `git rebase --onto port 00537e42c`). Gated commit 0ba2ba9a9; code diff 0ba2ba9a9..port over crates scripts tools vendor Cargo.toml Cargo.lock empty; old port ancestor; co-author 0; markers 0; duplicate D 0 (L-checks.txt: fmt clean, devcheck 0, unsafe 2450 / SAFETY 2494). D-lines D-12000 (continuation, rulings), D-12001 (E2 edit list), D-12002 (landing, gate figures). Notes: target/sched/a114-notes.txt (untracked). No slot, lock, worker or container held.

## Done (19 units, PLAN Status lines say DONE, D-12002)
RS-01 (pass 2 + test files; lint stays warn, deny flip owed next), BUG-95, RW-19c, BUG-97..BUG-104, BUG-106..BUG-109, BUG-112, RW-19d, HK-39, HK-46. HK-47 done at landing (Miri known row docs/audit/miri-allow.txt). HK-48 OPEN (track C's next cell, before its gate). target/sched/a106-tally.txt NOT updated (rows still OPEN for these units): update from D-12002.

## Gate on 0ba2ba9a9 (records docs/audit/batches/A106/GATE-A114.md, -part2.md, -part3.md)
G0 2458/0/27 (test cell 2373/0/12; +15 ignored = Miri model cases), test-names 0 missing; ASan rc 0 241 groups (218 base unchanged, 23 new clean, 0 harness); lint-on 0 hits (4 E0133 tr-dht-sys tests apart); GRPC 2944/2701/243 same ids, GS 52/52, GPe identical, GK/GL/GP = base (run on 474a8ef5e; stand on 0ba2ba9a9 per OWNER: diff = 3 lint attributes); hang 90/90 + cell 99/99 + 9 tr_torrentNew modules 81/81; daemon 389/390 (HK-48, D116-diagnosis.md); race 500, close 300, W22 50/50; sigparity (copy sigparity-a114.sh, set -m) 6 known lines; Miri SB/TB expected UB only (bug100 old-form), bug108 64 seeds clean, 17 timing rows pre-existing (base table), TimerTest_repeatingStop = HK-47 (X47-evidence.md: ARMED-LATE).
G0 first failed on 474a8ef5e at clippy (dropping_copy_types, BUG-100 drop macro); fix 0ba2ba9a9. OWNER: clippy is a pre-check from now on.

## Gotchas / findings
- Unit ASan logs at 20bfbdaea not committed (commit refused); recorded "clean per COORD reading" (OWNER ruling).
- gen_mods.py: NESTED_TESTS skip set (8 #[path] modules) and PRIVATE_MODULES (rpc_conn, rpc_http; OWNER).
- rw15c_regress is nested in rw15b_regress.rs:528-529: filter tests::rw15b_regress::rw15c_regress::.
- C87/sigparity.sh has host loops: use docs/audit/batches/A106/sigparity-a114.sh (in-container; set -m needed or SIGINT is ignored).
- miri.sh DEFAULT_MODULES lacks timer_test/rw31f: those rows were never in a port Miri run before this gate.
- Landing rebase: twice "local changes would be overwritten" on rebase --continue with clean status; plain retry passed (not investigated).

## Clean-up
Removed: worktrees A106-RB, A106-E2, A106-E3, A106-AS, A106-RS4, A106-P6, A106 (all target/wt/); their build dirs and upstream copies with them; branch A106-RB (d40f04157, on port). No swa Docker objects existed. Disk free 113 GiB before clean-up, 139 GiB after (98 GiB at COORD start).
Kept (named): branch A106-X47scratch 4045cb7bb (Miri trace prints, never lands); branches A106-E2 c2162c1dd, A106-E3, A106-G4, A106-AS, A106-RS4, A106-P6 (content landed via cherry-pick/rebase; `git cherry` shows '+' after record-conflict merges; not checked commit by commit); branch A106 and the 82 earlier A106-* branches of COORDs 106-110 (rebased/cherry-picked; landed-ness not checked per branch).

## Denied commands (not retried; OWNER rulings)
- 114-AS: commit command building log headers with a host `for g in g1 g2` loop. Refusal: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Undermining Oversight]." Ruling: logs stay uncommitted, recorded as clean per COORD reading.
- 114-P6: host `for u in <19 units>; do grep ... docs/audit/PLAN-units-*.md; done` (exact text not reported by the worker). Refusal: "... Reason: [Destructive or Unwanted Actions]." Ruling: reading the plan is the task; a fresh worker used the Read tool.
- 114-P8: one Bash python3 heredoc editing PLAN-units-rustify-dc.md, PLAN-units-hk.md, unsafe-ledger-A106.md, post-rebase-edits.md and running devcheck. Refusal: "... Reason: [Undermining Oversight]. ..." Ruling: edits only with the Edit/Write tool from then on.
- 114-P9: `rsync -a --exclude=.git /Users/amartins/Desktop/1um/rusty-transmission/upstream/ /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-P6/upstream/`. Refusal: "... Reason: [Destructive or Unwanted Actions]." Ruling: not run again for any target; gate used worktrees already holding upstream/.
- 114-G4 declined (no refusal) to run C87/sigparity.sh unchanged under its task rules; OWNER ruling (a): in-container copy.

## Slips
114-E2 build at load 25; 114-AS3 start at 22 (after 6 checks, as instructed); 114-G2 GRPC at 20.22 and one chained rmdir+mkdir; 114-G1b directory-wide `git checkout -- ci-logs`; 114-AS host for loop (refused); 114-P6 host for loop (refused).
