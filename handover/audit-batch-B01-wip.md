# B01 wip (COORD 1, wave 1 done)

Wave 1 units (dependency order): HK-03, HK-01, HK-02, HK-04, HK-05, HK-09: all closed.
Remaining for wave 2: HK-06 (sonnet, M), HK-11 (sonnet, S; dep HK-01 done), UNS-00 (sonnet, S; dep HK-01 done). Then batch end: GDC (`scripts/docker-ci.sh`, both platforms), `handover/audit-batch-B01.md`, unit status column in docs/audit/PLAN.md.
D- block D-700..D-799. Used: D-700..D-713 (HK-01), D-720 (HK-02), D-721 (HK-04), D-722 (HK-05), D-723 (HK-09), D-730 (HK-09 citation rule), D-731 (wave G0). Next free: D-724 for units, D-732 for COORD.
Unit docs: docs/audit/batches/B01/<unit>.md. Logs: ci-logs/<gate>-B01-<unit>.log. G0 baseline now 836/0/14, unsafe 3830 excl. shim.

| unit | status | commits on port | evidence |
|---|---|---|---|
| HK-03 | closed | a5da015, 826b15c | 39 ci-logs files committed; 0 cited ci-logs paths missing (HK-03.md) |
| HK-01 | closed | 65a56d4 | D-700..D-713; ci-logs/devcheck-B01-HK-01.log 0 findings |
| HK-02 | closed | c22d500, ef0d5ac, 760463c | ci-logs/ci-B01-HK-02.log CI PASSED 836/0/14, unsafe 3830; ci-logs/miri-B01-HK-02.log no UB (13 unsupported); litter 0 after ci+miri; 257 litter dirs deleted; pyc untracked; new DEV row test_fixtures.013 |
| HK-04 | closed | a77b932, 760463c | step [g] devcheck in ci-inner.sh, 0 findings in ci-B01-HK-02.log |
| HK-05 | closed | e2085be, 80f6937 | ci-logs/swarm-B01-HK-05-u7-{lpd,trk}-ref-to-rs.log: udp-route=1, PASS |
| HK-09 | closed | b6b4f92 | 27 paths deleted under D-730, 9 build dirs + target/debug kept (live use); target/ 42G -> 33G |

Wave-end G0 on integrated head: ci-logs/ci-B01-w1.log (D-731).

Gotchas:
- Host has no `timeout`; use `perl -e 'alarm shift; exec @ARGV' <s> <cmd>`.
- `upstream/` is a submodule: empty in a fresh worktree; devcheck needs it (copy or mount it read-only; never commit it).
- A worktree's `target/linux` may be a symlink to MAIN's build (worker D used it for swarm).
- HK-09's literal grep gate is unusable; see D-730.
- A running container `reverent_raman` (image rusty-transmission/transmission:arm64) is not ours; leave it.

## Wave 2 (COORD 4, D- block D-1000..D-1099)
| unit | status | branch / worktree |
|---|---|---|
| HK-06 | done (62a4b62 batch end; integrated 2bf4bfe, 3a09803, 10ce2c5, 84d225f, d472cab) | B01-HK-06 (removed at close); D-1100..D-1103 |
| HK-11 | closed | 8fa9c29, 6288c80 (D-1000, D-1001; review PASS; devcheck 0) |
| UNS-00 | closed | 9d57d8a, 5531415 (D-1002; review PASS; ci-B01-UNS-00.log 836/0/14, unsafe 3830; devcheck 0) |
