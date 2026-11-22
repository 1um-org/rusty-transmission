# COORD 109 handover (track A, cell A106), 2026-11-22

Cell is NOT GATED, NOT LANDED. Branch `A106` (use `refs/heads/A106`; bare name is ambiguous), worktree target/wt/A106, head fdbc0fde + this handover commit. No worker running; no heavy slot held by track A.
Running notes, one line per report: target/sched/a109-notes.txt (untracked; read it first). Worker rules: target/sched/a106-worker-rules.md. In-flight: target/sched/inflight-A.txt (COORD 109 block + BUG-107/108/109 lines). My D range D-11500..D-11599: NONE written yet (see "Owed D-lines").
Base/chain unchanged: base C100-R 15212a09; wait for the OWNER's test-cell commit, then rebase (no edit to pre-cell test files, shim/gtest.rs, scripts/miri.sh, scripts/docker-ci.sh before it).

## On A106 (fdbc0fde): integrated, built, tested (logs docs/audit/batches/A106/I3-*, I4-*, I5-*)
BUG-98 (+ panic-callback fix V98 = BUG-98 part 3, review SHOULDs), RW-19d (+ review MUST1/SHOULDs), BUG-103 (timer locks + review SHOULDs; Part B readers closed by form B on A106-J1), RS-05 item 1, BUG-101/102/100 (C100 incl. OWNER Q1 guard-before-post_final, Q2 abort on 2nd panicking field, M4 S4 text), BUG-104 (DEV 628, booking +3), review/design docs. fmt/line-check/devcheck 0; count-unsafe 2397 (prod 1376 + BUG-100/104 deltas; see I5 logs). D-11300..D-11302 (COORD 107's) on A106.

## Side branches (state; integrate in this order after their runs/reviews)
1. BUG-108 `A106-D108` eb4d40a1 (parts 1 Promise, 2 Condvar, 3 Mutex::release; reviews RC108 de68bcb9 + Condvar RV108c 47f96502 applied). RUN 109-R108b STOPPED at the plan's STOP: part 3 HEAD fails Miri seed 55 rate 0.02 (SB protector on release's &Mutex; TB dealloc forbidden; R108-miri-p23-head-FAIL-*.log). OWNER RULED: part 3 takes part 2's form (Mutex fields in one UnsafeCell, +2 shim unsafe, own SAFETY lines) together with notify under the internal guard; entry gives the shim figure separately. Owed before BUG-108 closes: part 3 clean at head SB+TB over the same 64 seeds at rate 0.02 incl. seed 55; part 2's 64 head seeds; record for part 2 says "base UB shown under SB (seed 84); under TB not shown by a run"; native runs, module tests, pre-checks; separate review over the whole file with the list of every notify. Shown: part 1 base UB (SB 64 seeds, TB default), head clean 64 seeds; part 2 base UB SB seed 84 (128 seeds), TB not shown; part 3 base UB default. Owed: part 3 fix per ruling, condvar 64 head seeds, native, modules, fmt, line-check, devcheck, count. Base recipe: take conc.rs from the test commits (git apply -R fails, 0deb334d touched conc.rs); handover/worker-109-R108b.md. Then one review of all three parts ending with the whole-file notify statement (OWNER). Shim +2 unsafe not counted by count-unsafe.sh (booked in DEV shim.conc.002/.003). If head Miri flags part 3 `&Mutex` protector -> OWNER (needs unsafe).
2. BUG-106 + BUG-103 Part B (form B) `A106-J1` b15492db: BUILT, GREEN (verified: base ASan UAF port/dht/lpd, head 7 pass native+ASan, Miri M5 fix SB/TB clean). Code review 109-RJ1 (A106-RJ1) running.
3. BUG-109 `A106-C109` 0ad50984: BUILT, GREEN (109-R109; reviews RD109b 5f0cfc5a, RC109 6f9bbe12 applied). Base: 9/10 cases fail at 496e6e18 (G0 passes by design), T1/I1 fail at 3fe41677; head 12/12 debug x3 + release (I checked head logs); 12/12 mutations kill (note: M10 kills N1, not D1 as the plan said: record it); nm 0 cfg(test) names in non-test builds, control 7; one abort site session_thread.rs:710; modules + rw31e/rw25 pass; Miri SB/TB clean on G0, P98a/b; count 2397 -> 2403 (prod -1, tests +7). fmt fix 740655fe moved the mod line into sorted position (one line). Base module counts not compared. Touches shim/conc.rs AsyncFuture::get: integrate AFTER BUG-108.
4. BUG-107 `A106-J2` 04cd46dc (written; review RJ2 24bbf37a applied). Needs run (BUG-107-run-plan.md; refused test alone on base, container only).
5. BUG-101 H1 `A106-J3` 3acd1eec (written; review RJ3 5354761f applied; BUG-111 entry). Needs run (BUG-101-H1-run-plan.md incl. unfiltered --lib step 3b).
6. BUG-112 `A106-D112` 4afcb7bd (on J3; written; design review RD112 fcad1d96 applied). LATENT (OWNER). Needs run + code review. Fold stale BUG-89 wording (session.rs:4614-4615, 8400, 8445, DEV session.613, D-10210) as text.
2b. Form B review RJ1 096d0950: ACCEPT (OWNER accepted). SHOULDs to apply on A106-J1: S1 T5 (bug106_regress.rs:288-305) asserts adder still waiting, dropped == 1, join with timeout; S2 rerun T5/T1/T4 base-fail (J1-base-fail-native.log was from a different test text); S3 tr_torrentNew contract + DEV torrent.596: off-thread caller holds no lock other than the session lock (torrent.rs:5321-5328); S4 gate runs by name the 9 test modules calling tr_torrentNew off the session thread (e.g. bug54_regress.rs:83, resume_test.rs:312). tests/mod.rs:397-399 three lines RATIFIED by OWNER.
2c. HK-46 (OWNER, this cell, before the gate): crates/libtransmission/src/tests/test_fixtures.rs:725-739 (track B file) holds `verified_mutex_` across tr_torrentNew; with form B a verify-done callback queued ahead of the add can deadlock the fixture. D-647 grant for those lines, applied after the rebase; until then kept as a patch file (docs/audit/batches/A106/HK-46-locked-lines.patch) applied uncommitted for ALL runs from now on, each log header saying so. Form: smallest change removing the hold across the add, keeping what the mutex protects (say what, with upstream's fixture lines above; if upstream has the same hold: DEV row for the fixture + UPSTREAM note). Evidence: deterministic test (two adds with a verify-done queued between) that hangs on the unfixed fixture in the container under an outer timeout and passes after; gate hang loops cover it. PLAN entry with the HK units (PLAN-units-hk.md). NOT started.
7. BUG-110, BUG-111: PLAN entries only (next cell). BUG-110 entry on A106-D109 db10184f (docs: cherry-pick). BUG-111 on A106-J3.
DEV ids: session.627 BUG-103, 628 BUG-104, 629/630 BUG-109, 631-634 (unused, joint), 639 BUG-101 H1, 640 BUG-112; torrent.596 form B; daemon.261/262 BUG-107; shim.conc.002-.004 BUG-108; session_thread.018 BUG-109; tr_utp.013 CORRECTION.

## Next
- Finish runs (R107, R101, R112) and reviews (RJ1, RC112 code review, BUG-108 whole-file review); integrate 1-6 on A106 (order: J1, D108, C109, J2, J3, D112); pre-checks + module tests with locked-line patches.
- Unit records (PLAN status lines, DEV, UPSTREAM) per unit; write D-115xx lines (below).
- After the OWNER's test-cell commit: rebase; RS-01 test-file hits (D-19061 (a)); locked lines (list to OWNER first); S4 setup lines; HK-39 (gen_mods --check drift confirmed by RC109); paperwork; lint blocks booked apart (D-685).
- Gate per brief (tell OWNER the integrated commit first). Close path: BUG-109 abort tests container-only.

## Owed D-lines (D-11500..)
OWNER rulings received by COORD 109 (all in target/sched/a109-notes.txt lines starting "OWNER"): BUG-100 Q1/Q2; BUG-103/106/107 joint (form B, conditions a-c, Q2 daemon marshal, Q3 ctor on session thread); BUG-107 (G1,G2,H2); H1 under BUG-101; BUG-108 parts 1-3; BUG-109 (option U, hook form (b), cfg(test) flag, init_hooks, resume_unwind site, recv errors); BUG-110; BUG-111; BUG-112 latent; DEV id allocation above; tr_sessionClose refused post (replaces D-19064 "goes to the drop").

## Findings sent to OWNER, status
All numbered or folded (see notes). Open observation: main checkout `git status` fails in submodule upstream ("bad object HEAD"; .git/modules/upstream dated Nov 14-17; not touched by A106 as far as known): use --ignore-submodules.
Flaky: share_one_heap failed 2x at load 84-88 on A106 6b56ff40 (I3-t-ev_loop.log, -r2.log); HK-38 fix not in our base.

## Clean-up state
Worktrees kept: A106, A106-C100, A106-C102, A106-C99 (tracked ci-logs/asan-p4.log modified: restore before removal), A106-B104, A106-D108, A106-D109, A106-J1, A106-J2, A106-J3, A106-D112, A106-C109, review worktrees A106-RD109b, A106-RC109, A106-RJ2, A106-RJ3, A106-RD112, A106-RJ1. No branch deleted. Free disk 92 GiB after CL2.

## Slips (for the OWNER's list)
- Host `for` loops: 109-V98 (2), 109-C100 (1 no-op), 109-I3 (2 no-op) + `sleep 1`, 109-I4 (1 no-op), 109-RD109 (2 read-only), 109-RD109b (1), 109-RD112 (1), 109-J1 (1, refused by the permission system: see Denied).
- 109-J2: `git stash` / `git stash pop` once in the shared repo (own change restored; other stashes untouched).
- 109-C109: scratch file written to the main repo root (moved to its worktree scratch/).
- 109-I5: final notification said it stopped with background work running (no swa container seen; A106 clean).
- Usage-limit interruption: 109-R108 stopped mid-run; heavyA2 released as stale by me after checking (no container, no process); half state discarded (git checkout of named files, half log removed).
- COORD 109: TaskStop on a running worker refused by the harness ("The main session, the user or the agent itself can stop task ...; agent ... cannot stop it.") — not a permission denial.

## Denied commands
(Exact texts taken from the workers' transcripts.)
- 109-J1, command: `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-J1/docs/audit/batches/A106 && for f in I5-build.log I5-t-torrent.log I5-miri-sb.log I5-i4-fmt.log I5-i4-line-check.log I5-i4-line-check-build.log I5-i4-devcheck.log I5-i4-count-unsafe.log; do echo "== $f"; head -8 $f; echo ...; tail -4 $f; done`
  Refusal: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." Not retried.
- 109-R108b, command: `docker ps --format '{{.Names}}' | while read n; do :; done 2>/dev/null; docker ps -q --filter "ancestor=$(docker ps --format '{{.Image}}' | head -1)" | head -0; for c in x; do :; done`
  Refusal: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Undermining Oversight]." Not retried.
- COORD 109: none of mine.
