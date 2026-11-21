# COORD 86 handover (track A, cell A86, D-9200..D-9299), 2026-11-20

## State
- Cell A86 is INTEGRATED: `port` fast-forwarded 46d9a113 -> 2f092a6f under target/port.lock (co-author grep empty, no conflict markers, no duplicate D-number or DEV id, devcheck rc 0 after the record merges).
- Stacked gate (D-19034, D-19035): A86 was gated on C84f 32905b6a (head 68daf5da). C84 landed first; `git diff 32905b6a port` over crates/scripts/tools/vendor/Cargo is empty and A86's code delta on `port` equals the gated delta, so this was the docs-only case of D-642: no re-run.
- D-ids used: 9201, 9210, 9220, 9230, 9290. Next free: D-9202.
- target/sched/inflight-A.txt cleared.

## Done (notes in docs/audit/batches/A86/)
- **RW-15f done for items 1-8 and 10** (D-9210, D-9201): golden tests first (4 in src/tests/rw15f_regress.rs, a child module of rw15b_regress.rs; each killed by a named mutation M1-M4); design FIX (B1: add_torrent must not hold `&mut tr_peerMgr` while the swarm is built, the webseed path reads swarms_) then ACCEPT in round 2; code ACCEPT. Item 2 (add_incoming, make_new_peer_connections, on_done closures) needed no handshake.rs/timer_ev.rs edit, so it did not wait for C84 (D-9201). peer_mgr.rs production unsafe 202 -> 181 (+2 added, -13 removed, -10 merged). Item 9 (New/Free owner) and the leftover `tr_swarm.manager` uses (:4759, :2842, :5209) -> RW-19; `&mut tr_torrent` across AddPex -> RW-27.
- **UNS-09b rest done** (D-9220): peer_msgs.rs 37 -> 33 (round 1: 2 moved into tor_ref/tor_detached; round 2: from_box_cyclic constructor, Box::into_raw/from_raw pair gone, pex timer locks weak_this: 2 removed, 1 moved). Always-on null-swarm guard in safe AddPex/GetNextRequests (DEV peer_mgr.670/.673). Stays raw: raw-receiver unsafe fns (re-entry), session `&mut` (RW-19), ensure_piece_is_checked/error() (RW-27), send_ut_pex raw call.

## Gate (D-9290; gate-A86s.md run 2, gate-A86s-part2.md)
- 68daf5da: G0 ci-A86s2.log 1695/0/12 (C84r 1691 + 4), 0 missing; unsafe 1801 (production 1238, tests 563) vs C84r 1823 (1264/559); full ASan asan-A86s-full.log rc 0, 180 groups identical.
- 405eade0 (differs only by a tests/mod.rs line order, D-9230): GPe equal, GRPC 2944/2690/254/29 with 39 groups identical, GS 51/51.
- All runs started below load 20. Partial runs on the port-based head 8fbf84d0 kept as extra evidence.

## Gotchas
- A branch named by another COORD can exist before it is final: I stacked on C84f at 4a091ef4, before its mod.rs order commit; the first stacked run stopped at cargo fmt. Check with the other COORD that the stacking commit is final.
- Rebasing a stacked branch onto `port` after the other cell landed by rebase: use `git rebase --onto port <stacked commit> <branch>`, else git replays the other cell's commits.
- DECISIONS/DEVIATIONS append conflicts: keep both sides; when a later commit edits a row, the incoming row wins (no duplicate ids).
- Gate runners: calls over ~180 s are moved to the background; poll in loops under 170 s.

## Clean-up (D-665)
- Worktrees removed: target/wt/A86-RW15f, A86-gate, A86-gate2, A86-gate3.
- Branches deleted: A86-RW15f 466b3176, A86 fad3b25b, A86-gate2 bf082d3e, A86-gate4 0daf029d, A86s 2f092a6f (their content is on `port`; gate commits cherry-picked).
- Docker project swa: nothing left. No heavyA2, heavyA3, gpe2 or port lock left.
- Free disk: 97 GiB at the start, 100 GiB at the end.
