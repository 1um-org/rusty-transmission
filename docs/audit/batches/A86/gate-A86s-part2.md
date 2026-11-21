# A86 stacked gate (A86 on C84f), Part 2 (GPe, GRPC, GS)
Date 2026-11-20, GATE RUNNER 86-G4, COORD 86. Worktree target/wt/A86-gate2, branch A86-gate4 at 405eade0 (A86 stacked on C84f, OWNER ruling D-19035). Heavy slot heavyA3 held for all runs; GPe also under gpe2.lock (released with rmdir). Code unchanged. upstream/ present without .git. Disk 69 GiB free at start.
Loads and times: ci-logs/A86s-load-part2.txt (every run started below 1-minute load 20; no wait needed except 2 min before the build).

## Runs
- Release build `scripts/dev.sh cargo build --release -p daemon -p utils` -> ci-logs/build-A86s-release.log (+.rc = 0). start 19:40:30 load 19.21 15.28 8.94.
- GPe `scripts/difftest-peer.sh` -> ci-logs/difftest-peer-A86s.log (+ console ci-logs/difftest-peer-A86s.console.log, rc 0). The 8 MODE rows are identical to ci-logs/gpe-C84r.log and to ci-logs/difftest-peer-A85.log (compact 2746/2746, bitfield 3029/804, clientid 3608/3550, mse 2947/2947, announce 2968/1823, scrape 2685/2522, msgs 1900/1607, handshake 1572/1572); no crashes. start 19:40:53 load 17.37 15.17 9.08; end 19:45:26 load 14.18 15.59 10.99.
- GRPC `scripts/rpc-diff.sh`, no alarm wrapper -> ci-logs/rpc-diff-A86s.log, ci-logs/rpc-diff-A86s-results.json, console ci-logs/rpc-diff-A86s.full.log (+.rc = 0). Totals 2944 requests / 2690 identical / 254 differing / 29 classes = C84r base. The 39 `group` lines are identical to ci-logs/grpc-C84r.full.log; the 2944 OK/DIFF verdict lines identical to ci-logs/grpc-C84r.log. start 19:45:30 load 14.32 15.60 11.02; end 19:59:53 load 9.65 12.65 12.55.
- GS: all 51 scenarios of ci-logs/A85-gs-scenarios.txt (copy A86s-gs-scenarios.txt), `PROJ=swa scripts/swarm.sh <scenario> < /dev/null` one by one (driver ci-logs/A86s-gs-driver.sh, progress ci-logs/A86s-gs-progress.txt) -> ci-logs/swarm-A86s-<scenario>.log, summary ci-logs/gs-A86s-summary.log (51 RESULT lines + ALLDONE). 51/51 PASS, every rc 0, no re-run, no timeout; scenario/status/rounds/passed fields equal to gs-A85-summary.log. Highest 1-minute load at a scenario start 19.64. start 20:00:01 load 9.12 12.49 12.49; end 21:23:26 load 4.29 11.54 9.34. `docker compose -p swa down -v` afterwards: nothing left.

## Deviations
- Tracked ci-logs overwritten by the scripts (difftest-peer-p4.log, rpc-diff-p4.log, rpc-diff-p4-results.json, 51 swarm-p4-*) were restored with git checkout, one path per command, after copying to A86s names.

## Findings
- None. GPe, GRPC and GS equal the C84r/A85 base on every compared row.
