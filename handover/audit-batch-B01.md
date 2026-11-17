# Batch B01 handover (Setup, litter, gate exit codes; closed 2026-11-17)

Batch end commit: `62a4b62` (logs for tree `d472cab`). Track A, COORD 1, 4 and 5 (waves 1-2), COORD 3 (HK-12). Plan: `docs/audit/PLAN.md` §6, batch row B01 now marked done.

## Units closed (commits on port)

| unit | commits | decisions |
|---|---|---|
| HK-01 decisions record | 65a56d4 | D-700..D-713 |
| HK-02 test litter | c22d500, ef0d5ac, 760463c | D-720; new DEV row test_fixtures.013 |
| HK-03 ci-logs commit | a5da015, 826b15c | none |
| HK-04 devcheck in CI | a77b932, 760463c | D-721 |
| HK-05 swarm u7 route | e2085be, 80f6937 | D-722 |
| HK-06 harness exit codes | 2bf4bfe, 3a09803, 10ce2c5, 84d225f | D-1100..D-1103 (review: Miri timeout now fails, 10ce2c5 / D-1101; smoke-webui poll kept / D-1102) |
| HK-09 scratch and build dirs | b6b4f92 | D-723, D-730 (literal grep gate unusable, see below) |
| HK-11 upstream-watch fallback | 8fa9c29, 6288c80 | D-1000, D-1001 (review PASS, devcheck 0) |
| UNS-00 crate supply-chain gate | 9d57d8a, 5531415, d472cab | D-1002, D-1104 (see below) |
| HK-12 tools audit (COORD 3) | 44cc88d | D-900; 224 claims judged, 64 confirmed as HK12-B1..B41; BUG-56..61 |

Wave-end G0 on integrated head: `ci-logs/ci-B01-w1.log` (D-731). Doc-only slot commits: 459beb6 (D-621, D-622), d4fc8e9 (D-621).

## Evidence per gate (commit 62a4b62, tree d472cab)

- **ci.sh**: `ci-logs/ci-B01-final.log` ends `CI PASSED`.
  - `cargo test --workspace`: the 44 test-binary result lines sum to 836 passed, 0 failed, 14 ignored (baseline 836/0/14, no regression).
  - count-unsafe: `TOTAL unsafe=3830 SAFETY=3820`, MISSING 0 (unsafe excl. shim, same as baseline 3830).
  - devcheck `[g]`: 0 findings.
  - cargo-deny `[h]`: `advisories ok`.
- **docker-ci**: `ci-logs/docker-ci-B01.log` ends `DOCKER-CI PASS`. linux/arm64 PASS (145 s), linux/amd64 PASS (135 s). Per-arch logs: `ci-logs/docker-build-B01-{amd64,arm64}.log`, `ci-logs/docker-smoke-B01-{amd64,arm64}.log`.
- **Miri/ASan**: HK-06 asan verdict (3a09803): LSan-only exit explained; `docs/audit/asan-allow.txt` has no rows (buffer_test leaks are harness only), so no new BUG unit. HK-02 miri: no UB (13 unsupported), `ci-logs/miri-B01-HK-02.log`.
- **Swarm**: `ci-logs/swarm-B01-HK-05-u7-{lpd,trk}-ref-to-rs.log`, udp-route=1, PASS.
- **Plan check**: `docs/audit/check-coverage.py` (docs/audit/tasks.csv) reports `tasks 192 done 192 missing 0` after T179-T192 rows (D-621/D-622).

## Deferred or noted

- HK-09: the literal grep gate is unusable; accepted under D-730 (27 paths deleted, 9 build dirs and target/debug kept; target/ 42G to 33G).
- HK-12: `docs/audit/files/tools/rpcdiff/report.py.md` was never written (worker write refused by harness guard, retry denied). Per D-622 it is dropped from T180; report.py was judged directly by the opus reviewer. Not worked around.
- UNS-00 follow-up (D-1104): `.gitignore` (`debug`, `target`) had hidden 6 vendored files (vendor/syn/tests/debug/{gen,mod}.rs, vendor/cc/src/target/{apple,generated,llvm,parser}.rs), so fresh checkouts failed ci.sh [b]. Files restored byte-exact; `!/vendor/**` added.
- Miri known sites (D-1100) and asan leak gating (D-1103) are recorded in DECISIONS.md.
- Worktree `target/wt/HK-06` and branch `B01-HK-06` removed at batch close (merged into port).

## What B02 needs

- BUG-56..BUG-61 are slotted into B02 (D-621; PLAN.md §6-§8; tasks.csv rows T179-T192). BUG-61 goes with BUG-53; BUG-57 must land before BUG-09 (B11).
- The gates B02 relies on are now fail-on-failure (HK-06): ci.sh, docker-ci, and the harness scripts (asan, miri, rpc-diff, smoke-webui, disk-compat, count-unsafe, u10c).
- Baseline for B02 G0: 836 passed / 0 failed / 14 ignored, unsafe 3830 (SAFETY 3820), MISSING 0, devcheck 0.
- D- numbers: track-A block D-1100..D-1199, used D-1100..D-1104; next free is D-1105.
- Tracks B and C must rebase onto d472cab or later (D-1104).
- Gotchas: a fresh worktree has an empty `upstream/` submodule (devcheck needs it); docker-ci per-step logs use fixed `p5` names, copy them to batch names; the main tree has untracked files from tracks B and C (never add them).
