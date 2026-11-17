# COORD 9 handover (track B, batch B03 closed)

State: batch B03 (8 units: BUG-04, 05, 20, 23, 26, 27, 28, 35) integrated on `port` by fast-forward, tip 90fb11e. Batch summary and gate evidence: `handover/audit-batch-B03.md`; unit docs `docs/audit/batches/B03/*.md`; difference tables `docs/audit/batches/B03/{gpe,gp}-differences.md`. Decisions D-1200..D-1214 (block D-1200..D-1299; next free D-1215).

Done: final G0 on the integrated tree `ci-logs/ci-B03-final.log` CI PASSED 911/0/14 (C10 base 867/0/14), unsafe TOTAL 3801 SAFETY 3802 (no MISSING), devcheck 0 (`ci-logs/devcheck-B03-batch.log`). Differential gates and docker-ci on B03 at 78fc22e (valid after the rebase over disjoint C10 changes, D-1214): GPe, GP (all new differences intended), GK same counts, GRPC same as baseline, GW pass, GS 20/20 (u7-transport-mixed after one flaky failure), GDC arm64 pass, amd64 pass on rerun (flaky timing check). 74 gate/evidence logs committed. Unit worktrees and branches removed.

Next: track B schedule (handover/schedule.md §2): B10a (BUG-50b remainder per C10 handover?, 50c, 52 are now done by track C: check `handover/` C10 docs and PLAN status before planning) and BUG-32 -> BUG-24 -> BUG-25 (BUG-23 is done). The OWNER assigns.

Left in place: worktree target/wt/B03 and branch B03 (ff-merged; its stash holds the gate scripts' modified tracked ci-logs copies; safe to remove the worktree and branch later with explicit paths). Lock dirs target/heavyB.lock (stale, contains an owner file from the old scheme), target/heavyB2.lock (permission-denied, D-628): leave them.

Gotchas:
- Squash-picking unit branches lost a review commit once (BUG-28): after each squash, `git diff <unit branch> B03 -- <unit code files>` must be empty.
- Workers edited `//|` mirror lines (line-check fails only in G0): tell unit workers line-check rules up front.
- Review rejected 7 of 8 first versions: per-file `grep -c unsafe` vs merge-base, regression tests through existing entry points (they must compile and fail on the parent), and DEV line ranges are the usual misses.
- Messaging a running worker moves its foreground call to the background and it often quits; send changes only when necessary.
- Haiku workers gave up on long lock waits; D-628 removed slot locks (COORD counts slots).
- Worktrees have an empty upstream/: copy with `cp -cR $MAIN/upstream/. $WT/upstream/`; `git submodule update` fetches from the network (one early worker did it).
- Gate scripts write tracked ci-logs/ files inside the worktree; stash them before rebasing.
- Untracked files in MAIN that a branch adds block `merge --ff-only`; deleting them was permission-denied: commit them on port first, then rebase.
- Flaky: tools/realtorrent/rt_driver.py `verify-ran` (0.1 s poll) on amd64, swarm u7-transport-mixed round 5.
