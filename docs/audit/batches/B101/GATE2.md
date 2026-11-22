# B101 gate, runner 101-GB (GRPC, GS, hang loops, GDC smoke)

Gated head: ea48bceb (branch B101; code = RS-05, RW-19c S0-S3, BUG-96 on port fc1681f2). Worktree target/wt/B101-gate2, branch B101g2. Load and disk: ci-logs/B101g2-load.txt (disk 85 GiB free at build start).

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| GRPC `BUILD=1 scripts/rpc-diff.sh` (release, full) | rc 0; 2944 requests, 2701 identical, 243 differing, 29 distinct classes (425 occurrences); same counts as A98g; per-request section has the same 243 differing rows with the same ids and classes (compared after masking numeric values); differences to the A98g log are only timing/wall-clock fields (seconds_active, seconds_seeding, last_scrape_start_time), free space, and the stop-by-harness exit code (0 vs 137 in the add group line) | ci-logs/grpc-B101g.log, grpc-B101g-results.json, grpc-B101g.rc, grpc-B101g.console.log | A98g 2701/243 | 6.46 / 13.89 |
| GS (52 swarm scenarios, project swb) | 52/52 PASS, all rc 0; scenario names, status and rounds identical to gs-A98g-summary.log | ci-logs/gs-B101g-summary.log, swarm-B101g-*.log, gs-B101g.rc (0) | A98g 52/52 | 15.33 / 16.06 |
| Hang loops rw10 + rw13a (lib test binary 492f3d6a, C97 reduced form in container, no ptrace) | 60 serial + 30 parallel: 90/90 rc 0, hang=no, 24 passed per run | ci-logs/hang-B101g.log, hang-B101g.rc (0), hang-B101g-build.log | A98g 90/90 | 10.92 / 17.97 |
| GDC smoke `IMAGE=swb-gdc IMAGE_REPO=swb-gdc PLATFORMS=linux/arm64 scripts/docker-ci.sh` | rc 0, `DOCKER-CI PASS` (arm64 build ok, smoke PASS 147 s incl. REAL-TORRENT PASS, 7 files SHA-256 identical, step 9 download verified) | ci-logs/gdc-B101g.log, gdc-B101g.rc, gdc-B101g-smoke.log, gdc-B101g-real-torrent.log, gdc-B101g-try1.* | - | 17.67 / 19.12 |

## Findings
- F1 (script): `scripts/docker-ci.sh` does not pass IMAGE_REPO to `scripts/docker-build.sh`, which builds `${IMAGE:-rusty-transmission/transmission}`. With IMAGE_REPO alone (the brief's form) the build tags `rusty-transmission/transmission:arm64` and `:latest`, then fails `stale image` because `swb-gdc:arm64` was never built (ci-logs/gdc-B101g-try1.log, rc 1). The try1 run therefore re-tagged `rusty-transmission/transmission:arm64` and `:latest` to a build of ea48bceb (image d560810d7af5; before: c8f2e1cecb77). The passing run used `IMAGE=swb-gdc IMAGE_REPO=swb-gdc`.
- F2 (process): the first GDC call was issued without holding target/gdc.lock (the mkdir failed with "File exists" and the run call was sent in the same batch). The run in my worktree (try1) and a second run with the corrected form overlapped with a rerun by another agent in this worktree; the final PASS log is the corrected run. The swb-gdc images and the lock were already gone when I tried to remove them.
- F3: hang loops use the reduced container form (no SYS_PTRACE: added capabilities are forbidden), not the A95g gdb form; same as B99g2.
- The GS summary load was above 15 during the whole run (no timeout or failure). The GRPC and GS logs show no new class and no failure.
