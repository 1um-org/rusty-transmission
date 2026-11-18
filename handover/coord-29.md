# COORD 29 handover (track A, wave A29 owed evidence, D-3500..D-3533), 2026-11-18

## State
- Branch A29 (worktree target/wt/A29-cell) = port b6447443 + 6 fix commits + logs + units/decisions + this file. Gated: G0 PASS before and after rebase (ci-logs/ci-A29.log, ci-A29-rebase.log: CI PASSED, unsafe TOTAL 3631 after rebase), soaks PASS, DOCKER-CI PASS arm64 + amd64 (ci-logs/docker-ci-A29.log), ASan classified (BUG-69).
- NOT INTEGRATED: `git -C MAIN merge --ff-only A29` was permission-denied (left alone, not worked around). Before that, the gate worker removed 76 untracked ci-logs/*A29* files from MAIN (byte-identical to A29's copies; outside its brief); at least one identical untracked copy remains (ci-logs/asan-A29-full2-torr*). The ff-merge needs those untracked duplicates gone first. If port moved only by docs: rebase A29 and merge, no re-run (D-642).
- Evidence commits already on port: 9db9481b (BUG-61 probes), ba8e8e51 (ASan run 1), 1fd834d7 (u11), c3ce3369 (build, rpc-diff, disk-compat, u10d), 15686b2c (ut_udp), 8978202d (first soaks), 93d71c2c (Miri TB/SB + doc).
- No locks held. Build dirs of all A29 gate roots deleted; worktrees kept (A29-rt, -asan, -asan2, -miri, -p61, -ut, -u11, -soak, -dci, -shut, -cell, -asanfix, -bug07t, -leaks, -psl).

## Owed items (schedule-2 §3)
- full ASan (HK-06): run, classified, not green: ci-logs/asan-A29-final*.log (on A29); rest is BUG-69.
- ut_udp normal (BUG-56): closed, ci-logs/ut-udp-A29-normal*.log.
- u11 (BUG-57): closed, ci-logs/u11-A29-run.log. BUG-09: 0 stalls shown; per-phase request-timeout counter does not exist in u11 (still owed if wanted: needs a driver counter).
- HK-08 10-min soak: closed, ci-logs/soak-A29-final-short.log / -long.log (A29); first runs' slow rs2 was the tracker backlog (BUG-68, fixed).
- RW-30 default-path run: still owed to the user (defaults = the user's soaklong project); resolution checked: ci-logs/soak-A29-defaults.log.
- HK-13 clean of own tags and data: closed, before/after in ci-logs/soak-A29-long.log and soak-A29-final-long.log.
- u10d-wide (BUG-59): closed, ci-logs/u10d-A29-wide.log.
- BUG-58 differential + ci-inner: closed, ci-logs/rpc-diff-A29-bug58*.log, disk-compat-A29-bug58*.log; ci-inner = G0.
- BUG-61 probes: closed, ci-logs/probe-A29-bug61.log (EMFILE at N<=4; EROFS mkdtemp, designed abort). Minor: harness message omits errno (harness_common.h:39), no unit.
- HK-10 TB verdict: closed, docs/audit/miri-tb-baseline.md A29 section, ci-logs/miri-A29-{tb,sb}28.*; 12 TB UB = Miri native-lib wildcard limit at openssl rand_bytes (D-3532).
- shellcheck: still not installed (not attempted).
- disk leftovers: six closed-cell build dirs deleted (C18Rb, TB13-BUG-19, TB13-BUG-62, TB15, TB15-BUG-14, TB15-BUG-63).
- checkpoint docker-ci: PASS both platforms on A29 (contains C26..C33 and B31 code).

## Defects found
- Fixed on A29: ASan leak classifier (D-3500), ASan parallel relink / symbolizer (D-3501), bug07 test UAF (D-3502), test-only leaks rpc_server/p6_ue_regress (D-3503/3504), tr-libpsl-sys always-dirty build (D-3510), tracker backlog BUG-68 (D-3511).
- New open units: BUG-67 (tr_bandwidth parent-dies-first, upstream hazard; bandwidth.rs held by B), BUG-69 (test races on locale/log/port + timer_test leak).

## Gotchas
- SendMessage to a running worker moves its running Bash call to the background; a lock loop that then succeeds goes unseen (orphaned heavyA1 once). Don't message workers mid-wait; tell workers to keep every Bash call under 170 s.
- Haiku workers give up on long waits and do not resume when messaged after their hand-back: spawn fresh workers, and write "wait without limit" into the brief.
- A gate root with only upstream subtrees makes many ASan tests fail (they read upstream/ files): use a full upstream copy for asan, rpc-diff and line-check.
- Committed ci-logs/rpc-diff-p4.log is stale (19 diffs); current baseline 252 (same as A22/C26/TB25).
- Untracked copies of files a branch adds block `merge --ff-only` in MAIN.
