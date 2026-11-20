# A86 cell gate, Part 2, head 8fbf84d0 (PARTIAL)
Date 2026-11-20, GATE RUNNER 86-G2, COORD 86. Worktree target/wt/A86-gate2 (branch A86-gate2 from 8fbf84d0). upstream/ copied with rsync --exclude=.git. Heavy slot heavyA3 held. Code unchanged.
Stopped after the release build on COORD 86 message (OWNER ruling D-19035: gate moves to a new head stacked on C84f). GPe, GRPC and GS were NOT run on this head.

## Ran
- Release build `scripts/dev.sh cargo build --release -p daemon -p utils` -> ci-logs/build-A86-gate2-release.log (.rc = 0), 42 s.
- Loads (ci-logs/A86-load-part2.txt): start 19:37:13 load 16.59 7.35 4.84; end 19:37:57 load 26.27 11.37 6.46. Free disk 71 GiB at start.

## Not run
GPe, GRPC, GS (superseded by D-19035). gpe2.lock never taken. No Docker project swa started.

## Findings / deviations / denials
None.
