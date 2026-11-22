# B99 gate, part 2 (gate runner 99-G2; worktree B99-gate2, branch B99g2 at 3f71e8c0 = gated code of B99)

Base for comparisons: C97's own gate (C97 gate part 2, commit 40433726: grpc-C97g2-results.json, gs-C97g2.log) for GRPC and GS; gl-B92.log for GL (the form last recorded for the whole difftest-lib run). Build: `cargo build --release -p daemon -p utils` + `cargo test --no-run -p libtransmission` in the container, rc 0 (ci-logs/build-B99g2.log); df at build start 87 GiB free. Load lines: ci-logs/B99g2-load.txt.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| GL `scripts/difftest-lib.sh` (whole script, all modes incl. dht) | rc 0; from "== driver modes" on equal to gl-B92.log except the extra trailing `log: ci-logs/difftest-lib-p4.log` line (same 57 unclassified driver differences; dht 82 cases, 51 agree, 31 differ) | ci-logs/gl-B99g2.log, .rc, difftest-lib-B99g2.log | gl-B92.log (C97 gate part 2 had no separate GL) | 23.40 / 25.40 (see finding F1) |
| GRPC `scripts/rpc-diff.sh` (BUILD=1, full) | rc 0; 2944 requests, 2701 identical, 243 differing, 29 classes; results JSON equal to grpc-C97g2-results.json except `meta` (0 new rows, 0 changed rows, class lists and request names identical) | ci-logs/grpc-B99g2.log, .rc, grpc-B99g2-results.json | C97g2 (2701/243) | 25.29 / 4.99 |
| GS (`scripts/swarm.sh`, 52 scenarios, project swb) | 52/52 PASS; scenario, status, rounds and passed counts identical to gs-C97g2.log | ci-logs/gs-B99g2-summary.log, swarm-B99g2-*.log, B99g2-gs-driver.sh | C97g2 52/52 | 4.56 / 16.12 |
| Hang loops rw10 + rw13a (libtransmission lib test binary, filter `rw10 rw13a`, 18 tests per run; container, no ptrace, 900 s timeout per run) | 60 serial (RUST_TEST_THREADS=1) + 30 parallel: 90/90 rc 0, 0 hangs, 0 fails | ci-logs/hang-B99g2.log, B99g2-hang.sh | hang-A95g.log 90/90 | 16.71 / 3.43 |

## Findings
- F1 GL started at 1-minute load 23.40 (> 20; the load was not from this run: no other swb/gate container of this runner was up) and ended at 25.40; no failure or timeout; result identical to the base.
- Hang loops: the A95g script's stall watcher with gdb was not used (C97 reduced form, no ptrace); a hang would show as rc 124 after 900 s. None occurred.
- No crash simulated. No failure that passed on re-run.
