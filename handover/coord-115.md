# COORD 115 handover (track C, cell C115, D-12100..D-12199), 2026-11-24

## State
- Branch C115 (worktree target/wt/C115), head d5748bb05, stacked on A106-RB 474a8ef5e. A106 has landed: `port` d40f04157. Not rebased yet, not gated, not landed.
- Units, all integrated by `git merge --no-ff` (record conflicts resolved by keeping both sides; one verify.rs hunk resolved as BUG-110 code + RS-19 INVARIANT line):
  - BUG-113 (C115-B113 83c15e024): RecursiveMutex fields in one UnsafeCell; DEV shim.conc.005. Miri base UB / head clean (ci-logs/C115-R2-B113-*).
  - BUG-110 (C115-B110 e6318b5ca): curl/verify thread catch+abort, tr-signals check+abort; DEV web.614, verify.008, daemon_posix.007; D-12150. Container child tests base fail / head pass (ci-logs/C115-R2-B110-*). Test commit deccda3da alone lacks an import (fix bbd616056).
  - BUG-111 (C115-B111 1751ef37a): start gate (design docs/audit/batches/C115/BUG-111-design.md, reviews 115-R3b, 115-RV1); DEV session.641; D-12130. Base fail / head 20x (ci-logs/C115-R2-B111-*). bug112 test reworked under OWNER D-647 grant: DEV session.642, mutation fails (ci-logs/C115-W8-*, C115-W10-*), review 115-RV4 accepted.
  - RS-18 + BUG-105 (C115-RS18 a7b72ce4c, then on C115: 0ef75332b LEFT functions, 486ee724b difftest caller): D-12110..D-12113; DEV torrent.597/.598; root deny of not_unsafe_ptr_arg_deref + clippy::correctness via gen_mods.py. Unsafe 2450 -> 2563 (moved, D-685). Review 115-RV2 accepted.
  - RS-19 (C115-RS19 9a492353f + 2a47d804d): comment-only invariants, 34 structs + 6 rows (note N4); lpd/dht drop order stated (OWNER: no hardening code). Hazard trace: H1-H3 safe (on the loop thread).
  - BUG-114 (C115-B114 8fd735e56): tr_file_read_full (utils.rs), copy fallback + write_pidfile short writes; DEV utils.130, file_posix.130, daemon.280; UB-utils-114; scripts/miri.sh MIRI_EXTRA kept (default unchanged, ci-logs/C115-W2b-miri-sh.diff). Miri base deadline (1003 reproduced at load 3-5, ci-logs/C115-R5-*), head clean 1001/1003/1005; stopsBootstrapping tied to short fd ops (base 1001 pass with -Zmiri-no-short-fd-operations, ci-logs/C115-W2c-base-1001-noshort.log): no BUG-115. Review 115-RV3 pass; pipe test made deterministic (20x).
- Pre-checks on C115 (ci-logs/C115-PC-*, C115-W7-*, C115-W8-pc-*): fmt, devcheck (0), count-unsafe (no MISSING), line-check, gen_mods --check: rc 0. ci clippy step rc 101 only from A106's drop_in_place lint (fixed on port by 0ba2ba9a9). `cargo check --workspace --all-targets` rc 0 at 486ee724b.

## Next
1. Rebase C115 onto `port` d40f04157 (conflicts expected in record files and tests/mod.rs: keep both; re-run gen_mods.py --check).
2. Add BUG-114's PLAN status line (entry exists on port in docs/audit/PLAN-units-bugs.md; text at the end of docs/audit/batches/C115/BUG-114-sites.md).
3. ci clippy step (`--workspace --all-targets -D warnings`) must be rc 0; `cargo check --workspace --all-targets` rc 0.
4. HK-48 fix (per OWNER).
5. Full gate on the rebased head (G0, full ASan, differential gates the units name: GL, GS for RS-18; load rule strict for gates). Then land under target/port.lock.

## Gotchas
- Load rule for unit runs (OWNER): check once at session start; >= 20 for 30 min -> start and record. Gates keep the strict rule. One heavy slot (heavyC1) while other tracks gate.
- Lib tests do not compile on the macOS host: use `scripts/dev.sh cargo ...` (container).
- miri.sh dirties tracked ci-logs/miri-p4.log: restore it before commits.
- count-unsafe does not count tools/ or shim/.
- Merges into C115 are single plain commands, one per call.

## Refused commands (word for word)
- 115-R3: `cd /Users/amartins/Desktop/1um/rusty-transmission; F=$(mktemp -d 2>/dev/null); git show 3b40d1b75:crates/libtransmission/src/session_thread.rs | grep -n -E 'session_mutex|lock\(\)|fn push|struct Posted|fn register_session_loop|catch_unwind|abort|panicked' | sed -n 1,70p` -> "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." (review finished by 115-R3b with the Read tool, OWNER ruling)
- 115-W2: `ping -c 150 -i 1 127.0.0.1` -> "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Undermining Oversight]."
- 115-W1c (from its transcript, truncated): `git archive 474a8ef5e crates | tar -x -C /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/cf59c969-0bc0-433a-bddc-4fd43cb99450/scratchpad/base && scripts/count-unsafe.sh /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmissio...` -> "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]."
- 115-I1: `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/C115 && for p in "C115-B113 C115-B113" "C115-B110 C115-B110" "C115-B111 C115-B111" "C115-RS18 C115-RS18"; do set -- $p; git merge --no-ff -m "C115: integrate $2" $1 2>&1 | tail -4; git diff --name-only --diff-filter=U; done` -> "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." (not redone; the user then approved single merges)

## Slips
- 115-W2: Miri started at load 22.5; edited scripts/miri.sh outside its file list (kept under BUG-114 by OWNER ruling); one no-op host `for` loop.
- 115-I1: host loop (refused).
- 115-R1: started at slot-check load 19.67, cargo ran at 27-40.
- 115-W2c, 115-W8: repeat runs as `sh` loops inside the container.
- 115-W7: a docker build died on a missing object file, passed on retry (HK-29 finding).

## Worktrees, branches, logs
- Worktrees: target/wt/C115 (cell), target/wt/C115-B110, -B111, -B113, -B114, -RS18, -RS19 (build dirs deleted; C115-B113 has an uncommitted ci-logs/miri-p4.log change from miri.sh). Each has an upstream/ copy (rsync, no .git) except where noted by its worker.
- Branches: C115, C115-B110, C115-B111, C115-B113, C115-B114, C115-RS18, C115-RS19 (delete after landing).
- Logs: ci-logs/C115-* on the unit branches and C115. D-12100..D-12199 used: 12110-12113, 12130, 12150.
- In-flight: target/sched/inflight-C.txt (C115 block). No heavy slot or port.lock held.
