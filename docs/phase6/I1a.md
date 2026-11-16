# Phase 6 integration I1a (Part A: merge)

Merged on `port`: units `ua`, `uc`, `u1` (in that order). Part B (G3 differential checks) was not requested for this integration.

## Merged commits (cherry-picked onto port)

| Unit | Original (branch) | On port | Content |
|---|---|---|---|
| ua | b5f23e3 | 92b19b8 | UB-blocklist-001, UB-resume-150, UB-session-552 fixed with regression tests; UB-session-551 not fixed |
| uc | c1d1570 | c7ac65f | UB-inout-001, UB-file_posix-001, UB-file_posix-002 fixed with regression tests |
| u1 | 1cc006a | e5a3149 | log.rs and tr_getopt.rs unsafe reduction, no behaviour change (daemon.rs caller edit) |

## Gate (merged tree, `scripts/ci.sh`, log `ci-logs/ci-p6-I1a.log`)

- CI PASSED (rc 0).
- Tests: 57 binaries, 768 passed, 0 failed, 14 ignored (baseline 762 / 0 / 14; +3 from ua, +3 from uc).
- count-unsafe: TOTAL unsafe=4202 SAFETY=4189, MISSING 0 (baseline 4274 / 4258; U1 -77 across log.rs, tr_getopt.rs and the daemon.rs caller, ua +4 and uc +1 in new tests and fixes).

## Ledger rows

- DEVIATIONS.md: rows appended from the unit docs. Ids renumbered where the unit's id was taken: `resume.101` is taken, so ua's row is `resume.501`; `session.101` is taken, so ua's row is `session.555`. Other ids were free and kept (`blocklist.101`, `inout.007`, `file_posix.103`, `file_posix.104`). Bug-fix rows use category `p6-fix` (ua wrote `fix`, uc wrote `p6-fix`); the header category list now names `p6-fix` and `p6-refactor` (D-604). U1's two `CORRECTION` rows (log.002, log.009) are appended as written.
- LEDGER.csv: a `; P6 <u> <commit>: ...` note on each module's source row (blocklist.cc, resume.cc, session.cc, file-posix.cc, inout.cc, log.cc, tr-getopt.cc, and the daemon.cc row for the daemon.rs caller edit). ua's unit doc said "LEDGER notes: none"; the brief's rule was applied anyway because the fixes change those modules.
- UPSTREAM_BUGS.md: append-only section `## Fixed in Phase 6` at the end. The status lines of the earlier entries are not edited. UB-session-551 is recorded as "not fixed: ..." (the triage premise is wrong, see docs/phase6/ua.md). UB-log-001 and UB-log-002 are recorded as no longer reproducible after U1, not fixed.

## Open items

- u1 is not closed. The p6-u1 worktree (`target/wt/p6-u1`) has uncommitted review fixes after 1cc006a (a null-argv guard in `tr_getopt` and a note on the private helpers, review U1-2 and U1-3, and docs/phase6/u1.md). They are not in this integration. The worktree and branch `p6-u1` were left in place. A follow-up integration is needed once that unit commits, with a new CI run.
- Unit branches ua and uc: worktrees and branches removed after the merge.
